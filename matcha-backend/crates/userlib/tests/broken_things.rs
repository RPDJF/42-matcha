use database::{Db, DbEnvVars};
use logger::Logger;
use userlib::UserlibEnvVars;
use userlib::caches::{self};
use userlib::creation::{self, validate_new_user};
use userlib::errors::GenericUserErrors::InternalError;
use userlib::models::ApiReqUser;

mod common;

use common::send_to_userlib;

#[tokio::test]
async fn double_email() -> Result<(), String>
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

	let correct_pw = "Str0ngPassword!";
	let email = "pomni@matcha.com";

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

	match send_to_userlib(id, email, correct_pw, &cache, &db).await {
		Ok(_) => return Err(format!("Email {email} was accepted!")),
		Err(i) => match i.error_code() {
			InternalError => return Err(String::from("Internal error occured!")),
			_ => println!("Email {email}: {} all good :)", i.error_code()),
		},
	}
	db.close().await.map_err(|e| format!("{e}"))?;
	Ok(())
}

#[tokio::test]
async fn bad_emails() -> Result<(), String>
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
	let correct_pw = "Str0ngPassword!";
	let emails = [
		"",
		"           ",
		"jax@matchacom",
		"jax@matcha.",
		"...@matcha.com",
		"i/dont^really&know!bro@matcha.com",
		"jax@matcha_com.com...com",
		"jax@matcha.com_",
		"jax@matcha._com",
		"        jax@matcha._com",
		"jax@matcha.com         ",
		"        jax@matcha.com         ",
		"FAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHHHHHHHHHHHHHHHHHHHHHHHHHHHH@matcha.com",
		"j@maaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaatcha.com",
	];

	for email in emails {
		match creation::generate_new_user(
			ApiReqUser {
				email_address: email.to_owned(),
				password: correct_pw.to_owned(),
				birth_date: Some(12),
			},
			&cache,
			&db,
			"id",
		)
		.await
		{
			Ok(_i) => return Err(format!("Email {email} was found to be valid!")),
			Err(i) => match i.error_code() {
				InternalError => return Err(String::from("Internal error occured!")),
				_ => println!("Email {email}: {} all good :)", i.error_code()),
			},
		}
	}
	db.close().await.map_err(|e| format!("{e}"))?;
	Ok(())
}

#[tokio::test]
async fn bad_passwords() -> Result<(), String>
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
	let passwords = [
		"",
		"weak",
		"Aa1!",
		"                ",
		"fahahahahahahahahhahahahaha",
		"012083018723012{}}{}{!{!@{}>!<@}}",
		"AAAAAAAAAAAAAAAAAAAAAaaaaaaa!",
		"AAAAAAAAAAAAAAAAAAAAAaaaaaaa912731892678712",
		"AAAAAAAAAAAAAAAAAAAAAaaaaaaa!",
	];
	let mut email = String::from("caine@matcha.com");

	for password in passwords {
		email += "m";

		match creation::generate_new_user(
			ApiReqUser {
				email_address: String::from(&email),
				password: password.to_owned(),
				birth_date: Some(12),
			},
			&cache,
			&db,
			"id",
		)
		.await
		{
			Ok(_) => return Err(format!("Password {password} was found to be valid!")),
			Err(i) => match i.error_code() {
				InternalError => return Err(String::from("Internal error occured!")),
				_ => println!("Password {password}: {} all good :)", i.error_code()),
			},
		}
	}
	db.close().await.map_err(|e| format!("{e}"))?;
	Ok(())
}

#[tokio::test]
async fn no_birth_date_in_creation() -> Result<(), String>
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

	let correct_pw = "Str0ngPassword!";
	let email = "pomni@matcha.com";

	match creation::generate_new_user(
		ApiReqUser {
			email_address: String::from(email),
			password: correct_pw.to_owned(),
			birth_date: None,
		},
		&cache,
		&db,
		"id",
	)
	.await
	{
		Ok(_) => return Err(String::from("Accepted without a birth date!")),
		Err(i) => match i.error_code() {
			InternalError => return Err(String::from("Internal error occured!")),
			_ => println!("{}: Refused without bappy :)", i.error_code()),
		},
	}
	db.close().await.map_err(|e| format!("{e}"))?;
	Ok(())
}
