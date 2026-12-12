/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 03:02:57 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 21:21:11 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

static LISTEN_ADDRESS: &str = "BACKEND_LISTEN_HOST";
static LISTEN_PORT: &str = "BACKEND_LISTEN_PORT";
static JWT_SECRET: &str = "BACKEND_JWT_SECRET";

#[derive(Clone)]
pub struct WebApiEnvVars
{
	addr: String,
	port: String,
	jwts: String,
}

impl WebApiEnvVars
{
	/// Creates a new struct containing the environment variables defined above,
	/// required to run the backend.
	/// # Result
	/// A fully populated `WebApiEnvVars` from environment.
	/// # Errors
	/// A String to display the missing environment variable, if any.
	pub fn new() -> Result<Self, String>
	{
		let jwts = std::env::var(JWT_SECRET).map_err(|e| format!("{JWT_SECRET} {e}"))?;
		if jwts.len() < 32 {
			return Err(format!(
				"{JWT_SECRET}: Key is too short (needs to be at least 32 characters long)"
			));
		}
		Ok(Self {
			addr: std::env::var(LISTEN_ADDRESS).map_err(|e| format!("{LISTEN_ADDRESS} {e}"))?,
			port: std::env::var(LISTEN_PORT).map_err(|e| format!("{LISTEN_PORT} {e}"))?,
			jwts,
		})
	}

	#[must_use]
	pub const fn api_address(&self) -> &String
	{
		&self.addr
	}

	#[must_use]
	pub const fn api_port_number(&self) -> &String
	{
		&self.port
	}

	#[must_use]
	pub const fn jwt_secret(&self) -> &String
	{
		&self.jwts
	}
}
