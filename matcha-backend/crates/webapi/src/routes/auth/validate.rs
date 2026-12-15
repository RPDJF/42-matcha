/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   validate.rs                                        :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/25 01:16:54 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/15 15:11:26 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::auth::{Origin, Session, create_cookie, create_token};
use crate::errors::ErrorTypes::{UserLibError, WebApiError};
use crate::errors::{FromWebApiErrors, WebApiErrorTypes};
use crate::globals::{Claims, HTTPResponse, OtpCode, WebApiState};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use error_details::ErrorDetails;
use time::Duration;
use userlib::creation::validate_new_user;
use userlib::errors::GenericUserErrors;
use userlib::models::{ApiRespBasicUser, HasUuid};
use userlib::retrieval::validate_login;

fn create_response<T: HasUuid>(
	jar: CookieJar,
	origin: &Origin,
	user_struct: T,
) -> (
	StatusCode,
	CookieJar,
	Json<HTTPResponse<'static, Claims<T>>>,
)
{
	let code = match origin {
		Origin::Login => StatusCode::OK,
		Origin::Register => StatusCode::CREATED,
	};

	let uid = user_struct.get_uid().clone();
	// TODO: proper issuer please!
	if let Ok(token) = create_token(&user_struct, uid, "user_validation") {
		let usr_ret = Claims {
			exp: token.exp,
			iat: token.iat,
			iss: token.iss,
			sub: token.sub,
			data: user_struct,
		};
		let cookie = create_cookie(
			"Authorization",
			format!("Bearer {}", token.data),
			Duration::weeks(2),
		);
		return (
			code,
			jar.add(cookie),
			Json(HTTPResponse::new(usr_ret, "validate")),
		);
	}
	(
		StatusCode::INTERNAL_SERVER_ERROR,
		jar,
		Json(HTTPResponse::err(WebApiError(ErrorDetails::from_webapi(
			WebApiErrorTypes::InternalError,
		)))),
	)
}

async fn validate_from_register(
	otp: &str,
	db: &WebApiState,
	session_id: &str,
	jar: CookieJar,
) -> (
	StatusCode,
	CookieJar,
	Json<HTTPResponse<'static, Claims<ApiRespBasicUser>>>,
)
{
	match validate_new_user(otp, &db.cache, &db.db, session_id).await {
		Ok(val) => create_response(jar, &Origin::Register, val),
		Err(error)
			if error.error_code() == GenericUserErrors::AddressInUse
				|| error.error_code() == GenericUserErrors::AccountExists =>
		{
			(
				StatusCode::CONFLICT,
				jar,
				Json(HTTPResponse::err(UserLibError(error))),
			)
		}
		Err(error) => (
			StatusCode::BAD_REQUEST,
			jar,
			Json(HTTPResponse::err(UserLibError(error))),
		),
	}
}

async fn validate_from_login(
	otp: &str,
	db: &WebApiState,
	session_id: &str,
	jar: CookieJar,
) -> (
	StatusCode,
	CookieJar,
	Json<HTTPResponse<'static, Claims<ApiRespBasicUser>>>,
)
{
	match validate_login(otp, &db.cache, &db.db, session_id).await {
		Ok(val) => create_response(jar, &Origin::Login, val),
		Err(error) => (
			StatusCode::BAD_REQUEST,
			jar,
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
) -> (
	StatusCode,
	CookieJar,
	Json<HTTPResponse<'static, Claims<impl HasUuid>>>,
)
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
		Origin::Login => validate_from_login(&otp_code.otp_code, &db, session.get_id(), jar).await,
		Origin::Register => {
			validate_from_register(&otp_code.otp_code, &db, session.get_id(), jar).await
		}
	}
}
