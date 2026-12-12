/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   env.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/07 19:50:48 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 03:59:54 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

static DB_USRNAME: &str = "MARIADB_USER_NAME";
static DB_PASSWRD: &str = "MARIADB_USER_PASSWORD";
static DB_ADDRESS: &str = "BACKEND_DATABASE_HOST";
static DB_PORTNBR: &str = "BACKEND_DATABASE_PORT";
static DB_DATANAM: &str = "MARIADB_DATABASE_NAME";

#[derive(Clone)]
pub struct DbEnvVars
{
	user: String,
	pass: String,
	addr: String,
	port: String,
	data: String,
}

impl DbEnvVars
{
	/// Creates a new struct containing the database variables defined above,
	/// required to run the backend.
	/// # Result
	/// A fully populated `DbEnvVars` from environment.
	/// # Errors
	/// A String to display the missing environment variable, if any.
	pub fn new() -> Result<Self, String>
	{
		Ok(Self {
			user: std::env::var(DB_USRNAME).map_err(|e| format!("{DB_USRNAME} {e}"))?,
			pass: std::env::var(DB_PASSWRD).map_err(|e| format!("{DB_PASSWRD} {e}"))?,
			addr: std::env::var(DB_ADDRESS).map_err(|e| format!("{DB_ADDRESS} {e}"))?,
			port: std::env::var(DB_PORTNBR).map_err(|e| format!("{DB_PORTNBR} {e}"))?,
			data: std::env::var(DB_DATANAM).map_err(|e| format!("{DB_DATANAM} {e}"))?,
		})
	}

	#[must_use]
	pub const fn db_user_name(&self) -> &String
	{
		&self.user
	}

	#[must_use]
	pub const fn db_password(&self) -> &String
	{
		&self.pass
	}

	#[must_use]
	pub const fn db_address(&self) -> &String
	{
		&self.addr
	}

	#[must_use]
	pub const fn db_port_number(&self) -> &String
	{
		&self.port
	}

	#[must_use]
	pub const fn db_database_name(&self) -> &String
	{
		&self.data
	}
}
