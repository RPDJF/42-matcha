/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   jwt.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 20:10:32 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 21:22:31 by fclivaz          ###   LAUSANNE.ch       */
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

pub static SECRET: OnceLock<String> = OnceLock::new();

/// Creates a JWT to return to the user.
#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::arithmetic_side_effects)]
#[allow(clippy::as_conversions)]
pub fn create_token<T>(data: T, res_id: String, iss: &str) -> Result<String, WebApiErrorTypes>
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

	let secret = SECRET.get_or_init(|| {
		// Safety: WebApiEnvVars is checked at the start of the app, therefore
		// this will be in a valid state.
		#[allow(clippy::unwrap_used)]
		let apienv = WebApiEnvVars::new().unwrap();
		apienv.jwt_secret().clone()
	});

	let ekey = EncodingKey::from_secret(secret.as_ref())
		.inspect_err(|e| Logger::err("JWT", &e))
		.map_err(|_e| WebApiErrorTypes::InternalError)?;

	let token = encode(&Header::default(), &token_data, &ekey)
		.inspect_err(|e| Logger::err("JWT", &e))
		.map_err(|_e| WebApiErrorTypes::InternalError)?;

	Ok(token)
}
