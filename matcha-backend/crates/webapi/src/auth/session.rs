/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   session.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 18:23:59 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 19:22:14 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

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
			id: Alphanumeric.sample_string(&mut rand::rng(), 32),
			origin,
		}
	}

	pub fn from_string(id: &str) -> Result<Self, ()>
	{
		let origin = match id.chars().next() {
			Some('l') => Origin::Login,
			Some('r') => Origin::Register,
			Some(_) | None => return Err(()),
		};

		let str: String = id.chars().skip(1).collect();

		if str.is_empty() {
			return Err(());
		}

		for char in str.chars() {
			if !char.is_alphanumeric() {
				return Err(());
			}
		}

		Ok(Self { id: str, origin })
	}
}

impl ToString for Session
{
	fn to_string(&self) -> String
	{
		format!("{}{}", self.origin, self.id)
	}
}
