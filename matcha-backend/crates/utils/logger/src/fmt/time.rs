/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   time.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/10 17:36:57 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/10 18:07:44 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use std::time::SystemTime;
use time::OffsetDateTime;
use time::macros::format_description;

#[inline]
pub fn timestamp() -> String
{
	let date: OffsetDateTime = SystemTime::now().into();

	date.format(format_description!(
		"[year]-[month]-[day] [hour]:[minute]:[second]"
	))
	.unwrap_or_else(|_e| String::from("[COULD NOT FORMAT TIME]"))
}
