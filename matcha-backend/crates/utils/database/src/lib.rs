use sea_orm::{Database, prelude::*};

#[allow(clippy::empty_enums)]
pub mod userlib;

static CONNECTION_STR: &str = "sqlite://./matcha.db?mode=rwc";

#[derive(Clone)]
pub struct Db
{
	db: DatabaseConnection,
}

impl Db
{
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
