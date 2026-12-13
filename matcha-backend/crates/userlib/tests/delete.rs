use database::{Db, DbEnvVars};
use logger::Logger;
use userlib::UserlibEnvVars;
use userlib::caches::UserCache;
use userlib::creation::validate_new_user;

mod common;
use common::send_to_userlib;

#[tokio::test]
async fn delete_by_id() -> Result<(), String>
{
	let cache = UserCache::new();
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

	let correct_pw = "Str0ngPassword!";
	let email = "jax_delete@matcha.com";
	let id = "genuinely_what_is_a_token";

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

	db.close().await.map_err(|e| format!("{e}"))?;
	Ok(())
}

#[tokio::test]
async fn delete_by_mail() -> Result<(), String>
{
	let cache = UserCache::new();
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
