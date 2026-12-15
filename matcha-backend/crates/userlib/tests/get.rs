use database::{Db, DbEnvVars};
use logger::Logger;
use userlib::UserlibEnvVars;
use userlib::caches::UserCache;
use userlib::creation::validate_new_user;
use userlib::models::ApiReqUser;
use userlib::retrieval::{check_credentials, get_user_by_id, get_user_by_mail};

mod common;
use common::send_to_userlib;

#[tokio::test]
async fn get_by_id() -> Result<(), String>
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
	let email = "pomni_get_id@matcha.com";
	let id = "genuinely_what_is_a_token";

	let otp = send_to_userlib(id, email, correct_pw, &cache, &db)
		.await
		.map_err(|e| format!("Cache insertion failed: {}", e.error_code()))?;

	let user = validate_new_user(&otp, &cache, &db, id)
		.await
		.map_err(|e| format!("Cache retrieval failed: {}", e.error_code()))?;

	let got_user = get_user_by_id(&user.uuid, &db)
		.await
		.map_err(|e| format!("Database retrieval failed: {}", e.error_code()))?;

	db.close().await.map_err(|e| format!("{e}"))?;
	got_user.map_or_else(
		|| Err(String::from("User was none??")),
		|u| {
			println!("Success! Email: {}, UUID: {}", u.get_email(), u.get_uuid());
			Ok(())
		},
	)
}

#[tokio::test]
async fn get_by_mail() -> Result<(), String>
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
	let email = "pomni_get_mail@matcha.com";
	let id = "genuinely_what_is_a_token";

	let otp = send_to_userlib(id, email, correct_pw, &cache, &db)
		.await
		.map_err(|e| format!("Cache insertion failed: {}", e.error_code()))?;

	let user = validate_new_user(&otp, &cache, &db, id)
		.await
		.map_err(|e| format!("Cache retrieval failed: {}", e.error_code()))?;

	let got_user = get_user_by_mail(&user.email_address, &db)
		.await
		.map_err(|e| format!("Database retrieval failed: {}", e.error_code()))?;

	db.close().await.map_err(|e| format!("{e}"))?;
	got_user.map_or_else(
		|| Err(String::from("User was none??")),
		|u| {
			println!("Success! Email: {}, UUID: {}", u.get_email(), u.get_uuid());
			Ok(())
		},
	)
}

#[tokio::test]
async fn log_in() -> Result<(), String>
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
	let email = "pomni_check_pw@matcha.com";
	let id = "genuinely_what_is_a_token";

	let otp = send_to_userlib(id, email, correct_pw, &cache, &db)
		.await
		.map_err(|e| format!("Cache insertion failed: {}", e.error_code()))?;

	let user = validate_new_user(&otp, &cache, &db, id)
		.await
		.map_err(|e| format!("Cache retrieval failed: {}", e.error_code()))?;

	let f = ApiReqUser {
		email_address: user.email_address,
		password: correct_pw.to_owned(),
		birth_date: None,
	};

	let got_user = check_credentials(&f, &cache, &db, id)
		.await
		.map_err(|e| format!("Login failed: {}", e.error_code()))?;

	db.close().await.map_err(|e| format!("{e}"))?;

	println!("Success! OTP: {got_user}");
	Ok(())
}
