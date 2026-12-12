/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   main.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 15:55:12 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 23:32:40 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

mod auth;
mod env;
mod errors;
mod globals;
mod logging;
mod routes;
use axum::Router;
use axum::middleware::from_fn;
use database::{Db, DbEnvVars};
use logger::Logger;
use std::error::Error;
use std::net::SocketAddr;
use tokio::signal::unix::SignalKind;
use tokio::signal::{self};
use userlib::UserlibEnvVars;
use userlib::caches::{UserCache, create_cache};

use crate::env::WebApiEnvVars;
use crate::globals::WebApiState;
use crate::logging::verbose_logger;

/// Installs the SIGINT and SIGTERM signal listeners.
/// We allow `.expect()` to be used becuase if we can't listen for SIGTERM we
/// might as well just not launch the app.
async fn shutdown_signals()
{
	let ctrl_c = async {
		signal::ctrl_c().await.unwrap_or_default();
	};
	let term = async {
		#[allow(clippy::expect_used)]
		signal::unix::signal(SignalKind::terminate())
			.expect("Failed to bind to terminate.")
			.recv()
			.await;
	};

	tokio::select! {
		() = ctrl_c => {},
		() = term => {},
	}
}

/// Starts the Matcha backend!
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>>
{
	Logger::info("STARTUP", &String::from("Starting matcha backend!"));

	let dbenv = DbEnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	let apienv = WebApiEnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	let _userlibenv = UserlibEnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;

	let str = format!(
		"mysql://{}:{}@{}:{}/{}",
		dbenv.db_user_name(),
		dbenv.db_password(),
		dbenv.db_address(),
		dbenv.db_port_number(),
		dbenv.db_database_name()
	);

	let database = Db::new(&str)
		.await
		.inspect_err(|e| Logger::fatal("STARTUP", &e))?;

	Logger::info("STARTUP", &String::from("Connected to database."));

	let datacache: UserCache = create_cache();

	let api_state = WebApiState {
		db: database.clone(),
		cache: datacache,
	};

	let app = Router::new()
		.nest(globals::API_V1, routes::get_routes())
		.nest(globals::API_V1, routes::post_routes())
		.with_state(api_state)
		.layer(from_fn(verbose_logger))
		.into_make_service_with_connect_info::<SocketAddr>();

	Logger::info("STARTUP", &String::from("Registered backend routes."));

	//TODO: Make this env variable!
	let listener = tokio::net::TcpListener::bind(format!(
		"{}:{}",
		apienv.api_address(),
		apienv.api_port_number()
	))
	.await
	.inspect_err(|e| Logger::fatal("STARTUP", &e))?;

	//TODO: ...and log it here.
	Logger::info(
		"STARTUP",
		&format!(
			"Bound to listener on {}:{} Waiting for connections...",
			apienv.api_address(),
			apienv.api_port_number()
		),
	);

	axum::serve(listener, app)
		.with_graceful_shutdown(shutdown_signals())
		.await
		.inspect_err(|e| Logger::fatal("STARTUP", &e))?;

	Logger::info("SHUTDOWN", &String::from("Signal recieved, terminating..."));

	database
		.close()
		.await
		.inspect_err(|e| Logger::fatal("SHUTDOWN", &e))?;
	Ok(())
}
