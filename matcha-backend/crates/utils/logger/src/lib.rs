/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   lib.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/10 17:35:24 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/10 19:52:04 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use std::fmt::Display;

use crate::levels::LogLevel;

mod fmt;
mod levels;

pub struct Logger {}

fn common_log(level: &LogLevel, ctx: &str, msg: &impl Display)
{
	let header = fmt::log_header(level, ctx);
	println!("{header} : {msg}");
}

impl Logger
{
	#[inline]
	pub fn debug(context: &str, message: &impl Display)
	{
		common_log(&LogLevel::Debug, context, message);
	}

	#[inline]
	pub fn info(context: &str, message: &impl Display)
	{
		common_log(&LogLevel::Info, context, message);
	}

	#[inline]
	pub fn warn(context: &str, message: &impl Display)
	{
		common_log(&LogLevel::Warn, context, message);
	}

	#[inline]
	pub fn err(context: &str, message: &impl Display)
	{
		common_log(&LogLevel::Error, context, message);
	}

	#[inline]
	pub fn fatal(context: &str, message: &impl Display)
	{
		common_log(&LogLevel::Fatal, context, message);
	}
}
