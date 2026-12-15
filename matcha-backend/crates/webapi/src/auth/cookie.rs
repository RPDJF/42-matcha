/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   cookie.rs                                          :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 19:28:21 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/15 01:47:05 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use std::borrow::Cow;

use axum_extra::extract::cookie::{Cookie, SameSite};
use time::SignedDuration;

pub fn create_cookie<'c, C, K>(key: K, val: C, dur: SignedDuration) -> Cookie<'c>
where
	K: Into<Cookie<'c>> + Into<Cow<'c, str>>,
	C: Into<Cookie<'c>> + Into<Cow<'c, str>>,
{
	Cookie::build((key, val))
		.http_only(true)
		.secure(!cfg!(debug_assertions))
		.same_site(SameSite::Lax)
		.path("/")
		.max_age(dur)
		.build()
}
