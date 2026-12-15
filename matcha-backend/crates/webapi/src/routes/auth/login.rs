/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   login.rs                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 16:30:10 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/15 01:47:42 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::auth::{Origin, Session, create_cookie};
use crate::errors::ErrorTypes::UserLibError;
use crate::globals::{HTTPResponse, OtpCode, SESSION_ID, WebApiState};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use time::Duration;
use userlib::errors::GenericUserErrors;
use userlib::models::ApiReqUser;
use userlib::retrieval::check_credentials;

/// Logs a user in.
/// Returns a JWT if the login is successful.
/// Well, at least it should. This is mock code for now.
pub async fn login(
	State(state): State<WebApiState>,
	jar: CookieJar,
	Json(payload): Json<ApiReqUser>,
) -> (StatusCode, CookieJar, Json<HTTPResponse<'static, OtpCode>>)
{
	let session = Session::new(Origin::Login);

	match check_credentials(&payload, &state.cache, &state.db, session.get_id()).await {
		Ok(val) => {
			let cookie = create_cookie(
				SESSION_ID,
				session.get_id().to_owned(),
				Duration::minutes(5),
			);
			(
				StatusCode::ACCEPTED,
				jar.add(cookie),
				Json(HTTPResponse::new(OtpCode { otp_code: val }, "login")),
			)
		}
		Err(error) if error.error_code() == GenericUserErrors::InternalError => (
			StatusCode::INTERNAL_SERVER_ERROR,
			jar,
			Json(HTTPResponse::err(UserLibError(error))),
		),
		Err(error) => (
			StatusCode::UNAUTHORIZED,
			jar,
			Json(HTTPResponse::err(UserLibError(error))),
		),
	}
}
