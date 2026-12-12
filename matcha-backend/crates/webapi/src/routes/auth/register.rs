/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   register.rs                                        :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 18:53:59 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/08 19:59:28 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::errors::ErrorTypes::UserLibErrors;
use crate::globals::{HTTPResponse, OtpCode, SESSION_ID};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use rand::distr::{Alphanumeric, SampleString};
use time::Duration;
use userlib::creation::generate_new_user;
use userlib::errors::GenericUserErrors;
use userlib::models::ApiReqUser;

use crate::globals::WebApiState;

/// Registers a new user.
/// Returns:
/// - 202 Accepted with the OTP Code used for validation as a result.
/// - - Also sends a `SessionID` HTTP-only cookie used for validation.
/// - 400 Bad Request on a wrong password or email.
/// - 409 Conflict if the email address already exists.
/// - 500 Internal Server Error if something goes horribly wrong in the API.
pub async fn register(
	State(state): State<WebApiState>,
	jar: CookieJar,
	Json(payload): Json<ApiReqUser>,
) -> (StatusCode, CookieJar, Json<HTTPResponse<'static, OtpCode>>)
{
	let id = jar.get(SESSION_ID).map_or_else(
		|| Alphanumeric.sample_string(&mut rand::rng(), 32),
		|cookie| cookie.value().to_owned(),
	);

	match generate_new_user(payload, &state.cache, &state.db, &id).await {
		Ok(val) => {
			let cookie = Cookie::build((SESSION_ID, id))
				.http_only(true)
				.secure(!cfg!(debug_assertions))
				.same_site(SameSite::Lax)
				.path("/")
				.max_age(Duration::minutes(5))
				.build();
			(
				StatusCode::ACCEPTED,
				jar.add(cookie),
				Json(HTTPResponse::new(OtpCode { otp_code: val }, "register")),
			)
		}
		Err(error)
			if error.error_code() == GenericUserErrors::AddressInUse
				&& error.error_code() == GenericUserErrors::AccountExists =>
		{
			(
				StatusCode::CONFLICT,
				jar,
				Json(HTTPResponse::err(UserLibErrors(error))),
			)
		}
		Err(error) if error.error_code() == GenericUserErrors::InternalError => (
			StatusCode::INTERNAL_SERVER_ERROR,
			jar,
			Json(HTTPResponse::err(UserLibErrors(error))),
		),
		Err(error) => (
			StatusCode::BAD_REQUEST,
			jar,
			Json(HTTPResponse::err(UserLibErrors(error))),
		),
	}
}
