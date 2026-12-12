/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 23:22:22 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 23:28:32 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

static PEPPER_STR: &str = "BACKEND_ARGON2_PEPPER";

#[derive(Clone)]
pub struct UserlibEnvVars
{
	pepper: String,
}

impl UserlibEnvVars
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
			pepper: std::env::var(PEPPER_STR).map_err(|e| format!("{PEPPER_STR} {e}"))?,
		})
	}

	#[must_use]
	pub const fn get_pepper(&self) -> &String
	{
		&self.pepper
	}
}
