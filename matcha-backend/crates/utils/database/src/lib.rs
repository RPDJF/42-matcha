use sea_orm::{Database, prelude::*};

#[allow(clippy::empty_enums)]
pub mod userlib;

static CONNECTION_STR: &str = "";

#[derive(Clone)]
pub struct Db
{
	db: DatabaseConnection,
}

impl Db
{
	#[cfg(debug_assertions)]
	pub async fn new() -> Result<Self, DbErr>
	{
		static DBPATH: &str = "./matcha.db";
		if let Ok(val) = std::fs::exists(DBPATH) {
			if val {
				std::fs::remove_file(DBPATH).unwrap_or_default();
				println!("{DBPATH} removed.");
			} else {
				println!("{DBPATH} was absent.");
			}
		}
		let conn = Database::connect(format!("sqlite://{DBPATH}?mode=rwc")).await?;
		conn.get_schema_registry("database::userlib::*")
			.sync(&conn)
			.await?;
		Ok(Self { db: conn })
	}

	#[cfg(not(debug_assertions))]
	pub async fn new() -> Result<Self, DbErr>
	{
		let conn = Database::connect(CONNECTION_STR).await?;
		conn.get_schema_registry("database::userlib::*")
			.sync(&conn)
			.await?;
		Ok(Self { db: conn })
	}
}

#[cfg(test)]
mod tests;
