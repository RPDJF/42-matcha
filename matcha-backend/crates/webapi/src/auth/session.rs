/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   session.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 18:23:59 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/13 21:16:25 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::errors::{FromWebApiErrors, WebApiErrorTypes, WebApiErrors};
use crate::globals::SESSION_ID;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::Cookie;
use logger::Logger;
use rand::distr::{Alphanumeric, SampleString};
use std::fmt::Display;

pub enum Origin
{
	Register,
	Login,
}

impl Display for Origin
{
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
	{
		match self {
			Self::Register => write!(f, "r"),
			Self::Login => write!(f, "l"),
		}
	}
}

pub struct Session
{
	id: String,
	origin: Origin,
}

impl Session
{
	pub fn new(origin: Origin) -> Self
	{
		Self {
			id: format!(
				"{origin}{}",
				Alphanumeric.sample_string(&mut rand::rng(), 32)
			),
			origin,
		}
	}

	pub fn from_string(id: &str) -> Result<Self, WebApiErrorTypes>
	{
		let origin = match id.chars().next() {
			Some('l') => Origin::Login,
			Some('r') => Origin::Register,
			Some(_) | None => return Err(WebApiErrorTypes::MalformedSessionID),
		};

		for char in id.chars() {
			if !char.is_alphanumeric() {
				return Err(WebApiErrorTypes::MalformedSessionID);
			}
		}

		Ok(Self {
			id: String::from(id),
			origin,
		})
	}

	pub fn from_cookie(jar: &mut CookieJar) -> Result<Self, WebApiErrors>
	{
		let res = jar.get(SESSION_ID).map_or_else(
			|| Err(WebApiErrors::from_webapi(WebApiErrorTypes::NoSessionID)),
			|cookie| -> Result<Self, WebApiErrors> {
				Self::from_string(cookie.value())
					.inspect_err(|e| Logger::warn("cookie_val", &format!("{e}")))
					.map_err(WebApiErrors::from_webapi)
			},
		);
		res.inspect_err(|_e| {
			*jar = std::mem::take(jar).remove(Cookie::build(SESSION_ID).path("/").build());
		})
	}

	#[must_use]
	pub const fn get_id(&self) -> &String
	{
		&self.id
	}

	#[must_use]
	pub const fn get_origin(&self) -> &Origin
	{
		&self.origin
	}
}
