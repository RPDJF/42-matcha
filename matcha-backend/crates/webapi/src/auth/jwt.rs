/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   jwt.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 20:10:32 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/15 01:21:15 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::env::WebApiEnvVars;
use crate::errors::WebApiErrorTypes;
use crate::globals::{Claims, SECONDS};
use jsonwebtoken::{EncodingKey, Header, encode};
use logger::Logger;
use serde::Serialize;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub static SECRET: OnceLock<Result<String, String>> = OnceLock::new();

/// Creates a JWT to return to the user.
#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::arithmetic_side_effects)]
#[allow(clippy::as_conversions)]
pub fn create_token<T>(
	data: T,
	res_id: String,
	iss: &str,
) -> Result<Claims<String>, WebApiErrorTypes>
where
	T: Clone + Serialize,
{
	let timestamp = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap_or_default()
		.as_millis() as usize;

	let token_data = Claims {
		exp: timestamp + SECONDS,
		iat: timestamp,
		iss: String::from(iss),
		sub: res_id,
		data,
	};

	let secret = SECRET
		.get_or_init(|| Ok(WebApiEnvVars::new()?.jwt_secret().clone()))
		.as_ref()
		.inspect_err(|e| Logger::err("ARGON2", &e))
		.map_err(|_e| WebApiErrorTypes::InternalError)?;

	let ekey = EncodingKey::from_secret(secret.as_ref())
		.inspect_err(|e| Logger::err("JWT", &e))
		.map_err(|_e| WebApiErrorTypes::InternalError)?;

	let token = encode(&Header::default(), &token_data, &ekey)
		.inspect_err(|e| Logger::err("JWT", &e))
		.map_err(|_e| WebApiErrorTypes::InternalError)?;

	Ok(Claims {
		exp: token_data.exp,
		iat: token_data.iat,
		iss: token_data.iss,
		sub: token_data.sub,
		data: token,
	})
}
