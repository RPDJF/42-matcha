/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   lib.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/09 18:55:55 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 03:02:24 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use sea_orm::Database;
use sea_orm::prelude::*;
use tokio::sync::OnceCell;

mod env;
mod userlib;

pub use env::DbEnvVars;

use crate::userlib::Entity;

#[derive(Clone)]
pub struct Db
{
	db: DatabaseConnection,
}

static INIT: OnceCell<Result<(), DbErr>> = OnceCell::const_new();
static INIT_TEST: OnceCell<Result<(), DbErr>> = OnceCell::const_new();

impl Db
{
	/// Creates a new connection to a database.
	/// # Returns
	/// - A result containing a `Db` struct, or a `DbErr` otherwise.
	/// # Errors
	/// - A `DbErr` containing the error that happened.
	pub async fn new(conn_str: &str) -> Result<Self, DbErr>
	{
		let conn = Database::connect(conn_str).await?;
		INIT.get_or_init(|| async {
			conn.get_schema_registry("database::userlib::*")
				.sync(&conn)
				.await
		})
		.await;
		Ok(Self { db: conn })
	}

	/// Creates a new TESTING connection to a database.
	/// `conn_str` is the connection string without the database name.
	/// `data_name` is the database name.
	/// This function will create a test database using `data_name`_test as its name.
	/// It will also clear it on the first initialization to get rid of old data.
	/// # Returns
	/// - A result containing a `Db` struct, or a `DbErr` otherwise.
	/// # Errors
	/// - A `DbErr` containing the error that happened.
	pub async fn test(conn_str: &str, data_name: &str) -> Result<Self, DbErr>
	{
		INIT_TEST.get_or_init(|| async {
			let base = Database::connect(conn_str).await?;
			base.execute_unprepared(&format!(
				"CREATE DATABASE IF NOT EXISTS `{data_name}_tests` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci"
			))
			.await?;
			base.close().await?;
			Ok(())
		}).await;
		let conn = Database::connect(format!("{conn_str}/{data_name}_tests")).await?;
		INIT.get_or_init(|| async {
			conn.get_schema_registry("database::userlib::*")
				.sync(&conn)
				.await?;
			println!(
				"Rows: {}",
				Entity::delete_many().exec(&conn).await?.rows_affected
			);
			Ok(())
		})
		.await;
		Ok(Self { db: conn })
	}

	/// Optional: Manually close the database (eg. during async tests).
	/// # Returns
	/// - Nothing?!
	/// # Errors
	/// - A `DbErr` containing the error that happened.
	pub async fn close(self) -> Result<(), DbErr>
	{
		self.db.close().await?;
		Ok(())
	}
}
