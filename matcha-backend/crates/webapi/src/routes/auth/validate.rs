/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   validate.rs                                        :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/25 01:16:54 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/11 23:37:48 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::errors::ErrorTypes::{UserLibErrors, WebApiErrors};
use crate::errors::FromWebApiErrors;
use crate::errors::WebApiErrorTypes::{self, InternalError, NoSessionID};
use crate::globals::{Claims, HTTPResponse, OtpCode, SECONDS, SECRET, SESSION_ID};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use error_details::ErrorDetails;
use jsonwebtoken::{EncodingKey, Header, encode};
use std::time::{SystemTime, UNIX_EPOCH};
use userlib::creation::validate_new_user;
use userlib::errors::GenericUserErrors;
use userlib::models::ApiRespBasicUser;

use crate::globals::WebApiState;

/// Creates a JWT to return to the user.
#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::arithmetic_side_effects)]
#[allow(clippy::as_conversions)]
pub fn create_token(user: ApiRespBasicUser) -> Result<Claims<String>, WebApiErrorTypes>
{
	//FIXME: Serialize the ApiRespBasicUser as the token data
	//		Alternatively, extract this in template function that serializes the
	//		T into the Token
	let timestamp = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap_or_default()
		.as_millis() as u64;

	let uuid = user.uuid.clone();

	let token_data = Claims {
		exp: timestamp + SECONDS,
		iat: timestamp,
		iss: String::from("user_validation"),
		sub: uuid.clone(),
		data: user,
	};

	let ekey =
		EncodingKey::from_secret(SECRET.as_ref()).map_err(|_e| WebApiErrorTypes::InternalError)?;

	let token = encode(&Header::default(), &token_data, &ekey)
		.map_err(|_e| WebApiErrorTypes::InternalError)?;

	Ok(Claims {
		exp: timestamp + SECONDS,
		iat: timestamp,
		iss: String::from("user_validation"),
		sub: uuid,
		data: token,
	})
}

/// Validates a user that's currently attempting to create an account.
/// Headers: Requires the same `SessionID` that was given in /register.
/// Body: requires an `otpCode` value in the body to match with the `DataCache`.
/// Returns:
/// - 201 Created if OTP and `SessionID` match. Creates the user.
/// - 400 If the OTP or `SessionID` are wrong or missing.
/// - 409 Conflict if the user already exists in the database.
pub async fn validate(
	State(db): State<WebApiState>,
	jar: CookieJar,
	Json(otp_code): Json<OtpCode>,
) -> (StatusCode, Json<HTTPResponse<'static, Claims<String>>>)
{
	if let Some(id) = jar.get(SESSION_ID).map(|cookie| cookie.value().to_owned()) {
		match validate_new_user(&otp_code.otp_code, &db.cache, &db.db, &id).await {
			Ok(val) => {
				if let Ok(token) = create_token(val) {
					return (
						StatusCode::CREATED,
						Json(HTTPResponse::new(token, "validate")),
					);
				}
				return (
					StatusCode::INTERNAL_SERVER_ERROR,
					Json(HTTPResponse::err(WebApiErrors(ErrorDetails::from_webapi(
						InternalError,
					)))),
				);
			}
			Err(error)
				if error.error_code() == GenericUserErrors::AddressInUse
					|| error.error_code() == GenericUserErrors::AccountExists =>
			{
				return (
					StatusCode::CONFLICT,
					Json(HTTPResponse::err(UserLibErrors(error))),
				);
			}
			Err(error) => {
				return (
					StatusCode::BAD_REQUEST,
					Json(HTTPResponse::err(UserLibErrors(error))),
				);
			}
		}
	}
	(
		StatusCode::BAD_REQUEST,
		Json(HTTPResponse::err(WebApiErrors(ErrorDetails::from_webapi(
			NoSessionID,
		)))),
	)
}
