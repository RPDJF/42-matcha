/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   login.rs                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 16:30:10 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 21:46:51 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use axum::Json;
use axum::extract::State;
use axum_extra::extract::CookieJar;
use userlib::models::ApiReqUser;

use crate::globals::{HTTPResponse, OtpCode, WebApiState};

/// Logs a user in.
/// Returns a JWT if the login is successful.
/// Well, at least it should. This is mock code for now.
pub async fn login(
	State(state): State<WebApiState>,
	jar: CookieJar,
	Json(payload): Json<ApiReqUser>,
) -> Json<HTTPResponse<'static, OtpCode>>
{
}
