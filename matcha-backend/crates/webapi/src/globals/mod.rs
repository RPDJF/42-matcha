/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 16:02:08 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 19:59:53 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use serde::{Deserialize, Serialize};

mod httpresponse;
mod statics;

pub use httpresponse::{HTTPResponse, ResponseData};
pub use statics::{API_V1, SECONDS, SECRET, SESSION_ID};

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
