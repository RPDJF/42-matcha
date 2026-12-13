use database::{Db, DbEnvVars};
use logger::Logger;
use userlib::UserlibEnvVars;
use userlib::caches::{self, UserCache};
use userlib::creation::{self, generate_new_user, validate_new_user};
use userlib::errors::GenericUserErrors::{self, InternalError};
use userlib::models::ApiReqUser;
use userlib::models::repo::BasicUserRepo;

mod common;
use common::send_to_userlib;

#[tokio::test]
async fn partial_update() -> Result<(), String>
{
	let cache = caches::UserCache::new();
	let env = DbEnvVars::new().map_err(|e| format!("Error with env vars: {e}"))?;
	let _userlibenv = UserlibEnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	let str = format!(
		"mysql://{}:{}@{}:{}",
		env.db_user_name(),
		env.db_password(),
		env.db_address(),
		env.db_port_number(),
	);
	let db = Db::test(&str, env.db_database_name())
		.await
		.map_err(|e| format!("Error with DB: {e}"))?;

	db.close().await.map_err(|e| format!("{e}"))?;
	Ok(())
}

#[tokio::test]
async fn full_update() -> Result<(), String>
{
	let cache = caches::UserCache::new();
	let env = DbEnvVars::new().map_err(|e| format!("Error with env vars: {e}"))?;
	let _userlibenv = UserlibEnvVars::new().inspect_err(|e| Logger::fatal("STARTUP", &e))?;
	let str = format!(
		"mysql://{}:{}@{}:{}",
		env.db_user_name(),
		env.db_password(),
		env.db_address(),
		env.db_port_number(),
	);
	let db = Db::test(&str, env.db_database_name())
		.await
		.map_err(|e| format!("Error with DB: {e}"))?;

	db.close().await.map_err(|e| format!("{e}"))?;
	Ok(())
}
