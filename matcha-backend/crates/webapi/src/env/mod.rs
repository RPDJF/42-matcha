/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 03:02:57 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 03:11:49 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

static LISTEN_ADDRESS: &str = "BACKEND_LISTEN_ADDRESS";
static LISTEN_PORT: &str = "BACKEND_LISTEN_PORT";

#[derive(Clone)]
pub struct WebApiEnvVars
{
	addr: String,
	port: String,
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
		Ok(Self {
			addr: std::env::var(LISTEN_ADDRESS).map_err(|e| format!("{LISTEN_ADDRESS} {e}"))?,
			port: std::env::var(LISTEN_PORT).map_err(|e| format!("{LISTEN_PORT} {e}"))?,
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
}
