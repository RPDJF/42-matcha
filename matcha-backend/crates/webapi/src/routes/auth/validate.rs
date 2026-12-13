/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   validate.rs                                        :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/25 01:16:54 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/13 21:18:03 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::auth::{Origin, Session, create_token};
use crate::errors::ErrorTypes::{UserLibError, WebApiError};
use crate::errors::{FromWebApiErrors, WebApiErrorTypes};
use crate::globals::{HTTPResponse, OtpCode, WebApiState};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use error_details::ErrorDetails;
use userlib::creation::validate_new_user;
use userlib::errors::GenericUserErrors;
use userlib::retrieval::validate_login;

async fn validate_from_register(
	otp: &str,
	db: &WebApiState,
	session_id: &str,
) -> (StatusCode, Json<HTTPResponse<'static, String>>)
{
	match validate_new_user(otp, &db.cache, &db.db, session_id).await {
		Ok(val) => {
			let uid = val.uuid.clone();
			// TODO: proper issuer please!
			if let Ok(token) = create_token(val, uid, "user_validation") {
				return (
					StatusCode::CREATED,
					Json(HTTPResponse::new(token, "validate")),
				);
			}
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(HTTPResponse::err(WebApiError(ErrorDetails::from_webapi(
					WebApiErrorTypes::InternalError,
				)))),
			)
		}
		Err(error)
			if error.error_code() == GenericUserErrors::AddressInUse
				|| error.error_code() == GenericUserErrors::AccountExists =>
		{
			(
				StatusCode::CONFLICT,
				Json(HTTPResponse::err(UserLibError(error))),
			)
		}
		Err(error) => (
			StatusCode::BAD_REQUEST,
			Json(HTTPResponse::err(UserLibError(error))),
		),
	}
}

async fn validate_from_login(
	otp: &str,
	db: &WebApiState,
	session_id: &str,
) -> (StatusCode, Json<HTTPResponse<'static, String>>)
{
	match validate_login(otp, &db.cache, &db.db, session_id).await {
		Ok(val) => {
			let uid = val.uuid.clone();
			// TODO: proper issuer please!
			if let Ok(token) = create_token(val, uid, "user_validation") {
				return (StatusCode::OK, Json(HTTPResponse::new(token, "validate")));
			}
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(HTTPResponse::err(WebApiError(ErrorDetails::from_webapi(
					WebApiErrorTypes::InternalError,
				)))),
			)
		}
		Err(error) => (
			StatusCode::BAD_REQUEST,
			Json(HTTPResponse::err(UserLibError(error))),
		),
	}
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
	mut jar: CookieJar,
	Json(otp_code): Json<OtpCode>,
) -> (StatusCode, CookieJar, Json<HTTPResponse<'static, String>>)
{
	let session: Session = match Session::from_cookie(&mut jar) {
		Ok(v) => v,
		Err(e) => {
			return (
				StatusCode::BAD_REQUEST,
				jar,
				Json(HTTPResponse::err(WebApiError(e))),
			);
		}
	};
	match session.get_origin() {
		Origin::Login => {
			let (code, resp) = validate_from_login(&otp_code.otp_code, &db, session.get_id()).await;
			(code, jar, resp)
		}
		Origin::Register => {
			let (code, resp) =
				validate_from_register(&otp_code.otp_code, &db, session.get_id()).await;
			(code, jar, resp)
		}
	}
}
