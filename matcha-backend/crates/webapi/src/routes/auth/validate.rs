/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   validate.rs                                        :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/25 01:16:54 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 20:58:02 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::auth::create_token;
use crate::errors::ErrorTypes::{UserLibErrors, WebApiErrors};
use crate::errors::FromWebApiErrors;
use crate::errors::WebApiErrorTypes::{InternalError, NoSessionID};
use crate::globals::{HTTPResponse, OtpCode, SESSION_ID};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use error_details::ErrorDetails;
use userlib::creation::validate_new_user;
use userlib::errors::GenericUserErrors;

use crate::globals::WebApiState;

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
) -> (StatusCode, Json<HTTPResponse<'static, String>>)
{
	if let Some(id) = jar.get(SESSION_ID).map(|cookie| cookie.value().to_owned()) {
		//TODO: Use the correct sessionID struct
		match validate_new_user(&otp_code.otp_code, &db.cache, &db.db, &id).await {
			Ok(val) => {
				let uid = val.uuid.clone();
				// TODO: proper issuer please!
				if let Ok(token) = create_token(val, uid, "user_validation") {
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
