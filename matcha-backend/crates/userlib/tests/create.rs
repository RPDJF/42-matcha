use database::{Db, DbEnvVars};
use logger::Logger;
use userlib::UserlibEnvVars;
use userlib::caches::{self};
use userlib::creation::validate_new_user;

use std::error::Error;

mod common;
use common::send_to_userlib;

#[tokio::test]
async fn successful_user_creation() -> Result<(), Box<dyn Error>>
{
	let cache = caches::UserCache::new();
	let env = DbEnvVars::new()?;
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

	let id = "genuinely_what_is_a_token";

	let correct_pw = "Str0ngPassword!";
	let email = "jax@matcha.com";

	let otp = send_to_userlib(id, email, correct_pw, &cache, &db)
		.await
		.map_err(|e| format!("Cache insertion failed: {}", e.error_code()))?;

	let user = validate_new_user(&otp, &cache, &db, id)
		.await
		.map_err(|e| format!("Cache retrieval failed: {}", e.error_code()))?;

	println!(
		"Success! Email: {}, UUID: {}",
		user.email_address, user.uuid
	);
	db.close().await?;
	Ok(())
}
