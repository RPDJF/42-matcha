/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   header.rs                                          :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/10 18:28:41 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/10 19:05:00 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::fmt::colors::{GREY, RESET};
use crate::fmt::timestamp;
use crate::levels::LogLevel;

pub fn log_header(level: &LogLevel, context: &str) -> String
{
	let stamp = timestamp();
	format!("<{}> [{GREY}{stamp}{RESET}] -- [{context}]", level.color())
}
