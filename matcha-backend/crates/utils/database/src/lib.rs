use sea_orm::{Database, prelude::*};

mod env;
mod userlib;

pub use env::EnvVars;

#[derive(Clone)]
pub struct Db
{
	db: DatabaseConnection,
}

impl Db
{
	/// Creates a new connection to a database.
	/// # Returns
	/// - A result containing a `Db` struct, or a `DbErr` otherwise.
	/// # Errors
	/// - A `DbErr` containing the error that happened.
	pub async fn new(conn_str: &str, init: bool) -> Result<Self, DbErr>
	{
		let conn = Database::connect(conn_str).await?;
		if init {
			conn.get_schema_registry("database::userlib::*")
				.sync(&conn)
				.await?;
		}
		Ok(Self { db: conn })
	}
	/// # Errors
	/// SHUT UP
	pub async fn close(self) -> Result<(), DbErr>
	{
		self.db.close().await?;
		Ok(())
	}
}
