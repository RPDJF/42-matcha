/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   main.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 15:55:12 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/10 19:52:46 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

mod errors;
mod globals;
mod routes;
use axum::{
	Router,
	http::Request,
	middleware::{self, Next},
	response::Response,
};
use database::{Db, EnvVars};
use logger::Logger;
use std::{
	error::Error,
	time::{Instant, SystemTime},
};
use tokio::signal::{self, unix::SignalKind};
use userlib::caches::{UserCache, create_cache};

use crate::globals::WebApiState;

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

async fn verbose_logger(req: Request<axum::body::Body>, next: Next) -> Response
{
	let method = req.method().clone();
	let uri = req.uri().clone();

	Logger::info("API REQ", &format!("{method} {uri}"));

	let start = Instant::now();
	let res = next.run(req).await;
	let elapsed = start.elapsed();

	Logger::info(
		"API RES",
		&format!(
			"{} {} {} ({:?})",
			res.status().as_u16(),
			res.status().canonical_reason().unwrap_or("?"),
			uri,
			elapsed
		),
	);

	res
}

/// Starts the Matcha backend!
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>>
{
	let env = EnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	let str = format!(
		"mysql://{}:{}@{}:{}/{}",
		env.db_user_name(),
		env.db_password(),
		env.db_address(),
		env.db_port_number(),
		env.db_database_name()
	);
	let database = Db::new(&str)
		.await
		.inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	let datacache: UserCache = create_cache();

	let api_state = WebApiState {
		db: database.clone(),
		cache: datacache,
	};

	let app: Router = Router::new()
		.nest(globals::API_V1, routes::get_routes())
		.nest(globals::API_V1, routes::post_routes())
		.with_state(api_state)
		.layer(middleware::from_fn(verbose_logger));

	let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
		.await
		.inspect_err(|e| Logger::fatal("STARTUP", &e))?;

	axum::serve(listener, app)
		.with_graceful_shutdown(shutdown_signals())
		.await
		.inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	database
		.close()
		.await
		.inspect_err(|e| Logger::fatal("SHUTDOWN", &e))?;
	Ok(())
}
