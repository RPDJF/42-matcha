/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/10 18:14:20 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/10 19:49:59 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

// We're importing colors....
#[allow(clippy::wildcard_imports)]
use crate::fmt::colors::*;

pub enum LogLevel
{
	Debug,
	Info,
	Warn,
	Error,
	Fatal,
}

impl LogLevel
{
	pub fn color(&self) -> String
	{
		match self {
			Self::Debug => format!("{CYAN}DBG{RESET}"),
			Self::Info => format!("{GREEN}INF{RESET}"),
			Self::Warn => format!("{YELLOW}WRN{RESET}"),
			Self::Error => format!("{RED}ERR{RESET}"),
			Self::Fatal => format!("{DARKRED}FAT{RESET}"),
		}
	}
}
