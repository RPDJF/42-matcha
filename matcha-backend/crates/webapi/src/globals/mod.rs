/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 16:02:08 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 22:19:58 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use axum::extract::FromRef;
use database::Db;
use serde::{Deserialize, Serialize};

mod httpresponse;
mod statics;

pub use httpresponse::{HTTPResponse, ResponseData};
pub use statics::{API_V1, SECONDS, SECRET, SESSION_ID};
use userlib::caches::UserCache;

/// Temporary. Will get deleted later.
#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OtpCode
{
	pub otp_code: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims<T: Clone>
{
	// Expires at
	pub exp: u64,
	// Issued at
	pub iat: u64,
	// Issued by
	pub iss: String,
	// Subject (EG. User ID, whatever the JWT refers to)
	pub sub: String,
	// Role of the user
	pub data: T,
}

#[derive(Clone)]
pub struct WebApiState
{
	pub db: Db,
	pub cache: UserCache,
}

impl FromRef<WebApiState> for Db
{
	fn from_ref(input: &WebApiState) -> Self
	{
		input.db.clone()
	}
}

impl FromRef<WebApiState> for UserCache
{
	fn from_ref(input: &WebApiState) -> Self
	{
		input.cache.clone()
	}
}
