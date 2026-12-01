use sea_orm::{Database, prelude::*};

mod userlib;

#[derive(Clone)]
pub struct Db
{
	db: DatabaseConnection,
}

impl Db
{
	/// Creates a new connection to a database.
	/// Since this is a debug-only function, this creates a sqlite backend.
	/// # Returns
	/// - A result containing a `Db` struct, or a `DbErr` otherwise.
	/// # Errors
	/// - A `DbErr` containing the error that happened.
	#[cfg(debug_assertions)]
	pub async fn new(opt_path: Option<&str>) -> Result<Self, DbErr>
	{
		let path: &str = opt_path.map_or("./matcha.db", |v| v);
		if let Ok(val) = std::fs::exists(path) {
			if val {
				std::fs::remove_file(path).unwrap_or_default();
				println!("{path} removed.");
			} else {
				println!("{path} was absent.");
			}
		}
		let conn = Database::connect(format!("sqlite://{path}?mode=rwc")).await?;
		conn.get_schema_registry("database::userlib::*")
			.sync(&conn)
			.await?;
		Ok(Self { db: conn })
	}

	/// Creates a new connection to a database.
	/// # Returns
	/// - A result containing a `Db` struct, or a `DbErr` otherwise.
	/// # Errors
	/// - A `DbErr` containing the error that happened.
	#[cfg(not(debug_assertions))]
	pub async fn new(path: Option<&str>) -> Result<Self, DbErr>
	{
		if let Some(conn_str) = path {
			let conn = Database::connect(conn_str).await?;
			conn.get_schema_registry("database::userlib::*")
				.sync(&conn)
				.await?;
			return Ok(Self { db: conn });
		}
		Err(DbErr::BackendNotSupported {
			db: "{empty}",
			ctx: "Path was None instead of a valid connection string.",
		})
	}
}

#[cfg(test)]
mod tests;
