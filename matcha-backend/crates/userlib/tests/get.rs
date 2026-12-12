use database::{Db, DbEnvVars};
use userlib::caches::UserCache;
use userlib::creation::validate_new_user;
use userlib::retrieval::{get_user_by_id, get_user_by_mail};

mod common;
use common::send_to_userlib;

#[tokio::test]
async fn get_by_id() -> Result<(), String>
{
	let cache = UserCache::new();
	let env = DbEnvVars::new().map_err(|e| format!("Error with env vars: {e}"))?;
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

	let got_user = get_user_by_id(&user.uuid, &cache, &db)
		.await
		.map_err(|e| format!("Database retrieval failed: {}", e.error_code()))?;

	db.close().await.map_err(|e| format!("{e}"))?;
	match got_user {
		Some(u) => {
			println!("Success! Email: {}, UUID: {}", u.email_address, u.uuid);
			Ok(())
		}
		None => Err(String::from("User was none??")),
	}
}

#[tokio::test]
async fn get_by_mail() -> Result<(), String>
{
	let cache = UserCache::new();
	let env = DbEnvVars::new().map_err(|e| format!("Error with env vars: {e}"))?;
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

	let got_user = get_user_by_mail(&user.email_address, &cache, &db)
		.await
		.map_err(|e| format!("Database retrieval failed: {}", e.error_code()))?;

	db.close().await.map_err(|e| format!("{e}"))?;
	match got_user {
		Some(u) => {
			println!("Success! Email: {}, UUID: {}", u.email_address, u.uuid);
			Ok(())
		}
		None => Err(String::from("User was none??")),
	}
}
