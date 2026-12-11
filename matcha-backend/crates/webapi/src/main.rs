/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   main.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 15:55:12 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/08 18:28:04 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

mod errors;
mod globals;
mod routes;
use axum::Router;
use database::{Db, EnvVars};
use std::error::Error;
use tokio::signal::unix::SignalKind;
use tokio::signal::{self};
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

/// Starts the Matcha backend!
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>>
{
	let env = EnvVars::new()?;
	let str = format!(
		"mysql://{}:{}@{}:{}/{}",
		env.db_user_name(),
		env.db_password(),
		env.db_address(),
		env.db_port_number(),
		env.db_database_name()
	);
	let database = Db::new(&str).await?;
	let datacache: UserCache = create_cache();

	let api_state = WebApiState {
		db: database.clone(),
		cache: datacache,
	};

	let app: Router = Router::new()
		.nest(globals::API_V1, routes::get_routes())
		.nest(globals::API_V1, routes::post_routes())
		.with_state(api_state);

	let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;

	axum::serve(listener, app)
		.with_graceful_shutdown(shutdown_signals())
		.await?;
	database.close().await?;
	Ok(())
}
