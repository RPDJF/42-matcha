/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   login.rs                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 16:30:10 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 23:52:31 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::auth::{Origin, Session, create_cookie};
use crate::errors::ErrorTypes::UserLibErrors;
use crate::globals::{HTTPResponse, OtpCode, SESSION_ID, WebApiState};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use userlib::errors::GenericUserErrors;
use userlib::models::ApiReqUser;
use userlib::retrieval::log_user_in;

/// Logs a user in.
/// Returns a JWT if the login is successful.
/// Well, at least it should. This is mock code for now.
pub async fn login(
	State(state): State<WebApiState>,
	jar: CookieJar,
	Json(payload): Json<ApiReqUser>,
) -> (StatusCode, CookieJar, Json<HTTPResponse<'static, OtpCode>>)
{
	let id = jar.get(SESSION_ID).map_or_else(
		|| Session::new(Origin::Login).to_string(),
		|cookie| cookie.value().to_owned(),
	);

	match log_user_in(&payload, &state.cache, &state.db, &id).await {
		Ok(val) => {
			let cookie = create_cookie(SESSION_ID, id);
			(
				StatusCode::ACCEPTED,
				jar.add(cookie),
				Json(HTTPResponse::new(OtpCode { otp_code: val }, "login")),
			)
		}
		Err(error) if error.error_code() == GenericUserErrors::InternalError => (
			StatusCode::INTERNAL_SERVER_ERROR,
			jar,
			Json(HTTPResponse::err(UserLibErrors(error))),
		),
		Err(error) => (
			StatusCode::UNAUTHORIZED,
			jar,
			Json(HTTPResponse::err(UserLibErrors(error))),
		),
	}
}
