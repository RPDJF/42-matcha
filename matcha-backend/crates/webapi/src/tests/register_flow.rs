use crate::env::WebApiEnvVars;
use crate::globals::{HTTPResponse, OtpCode, WebApiState};
use crate::{globals, routes};
use axum::Router;
use axum::http::StatusCode;
use axum_test::TestServer;
use database::{Db, DbEnvVars};
use logger::Logger;
use serde::{Deserialize, Serialize};
use std::error::Error;
use userlib::UserlibEnvVars;
use userlib::caches::create_cache;
use userlib::models::ApiReqUser;

#[derive(Serialize, Deserialize)]
struct Response
{
	pub origin: String,
	pub data: OtpCode,
}

#[tokio::test]
async fn successful_user_creation() -> Result<(), Box<dyn Error>>
{
	let dbenv = DbEnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	let apienv = WebApiEnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	let _userlibenv = UserlibEnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;

	let str = format!(
		"mysql://{}:{}@{}:{}",
		dbenv.db_user_name(),
		dbenv.db_password(),
		dbenv.db_address(),
		dbenv.db_port_number(),
	);

	let database = Db::test(&str, dbenv.db_database_name())
		.await
		.inspect_err(|e| Logger::fatal("STARTUP", &e))?;

	let api_state = WebApiState {
		db: database.clone(),
		cache: create_cache(),
	};

	let f = ApiReqUser {
		email_address: String::from("jax@matcha.com"),
		password: String::from("String1!"),
		birth_date: Some(12),
	};

	let app = Router::new()
		.nest(globals::API_V1, routes::get_routes())
		.nest(globals::API_V1, routes::post_routes())
		.with_state(api_state);

	let server = TestServer::new(app);

	let resp = server.post("/api/v1/auth/register").json(&f).await;

	resp.assert_status(StatusCode::ACCEPTED);

	let ruser: Response = resp.json();
	let sid = resp.maybe_cookie("SessionID").unwrap();
	let otpcode: OtpCode = ruser.data;

	let validate_thing = server
		.post("/api/v1/auth/validate")
		.json(&otpcode)
		.add_cookie(sid)
		.await;

	validate_thing.assert_status(StatusCode::CREATED);

	database
		.close()
		.await
		.inspect_err(|e| Logger::fatal("SHUTDOWN", &e))?;
	Ok(())
}
