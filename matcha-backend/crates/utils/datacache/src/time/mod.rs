/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/29 18:06:40 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/29 18:36:48 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use std::ops::Add;

/// Newtype for Seconds in order to make sure the user is passing in Seconds,
/// in case the Datacache ends up supporting other time frames (Milis, Hours)
pub struct Seconds(pub u64);
pub struct Minutes(pub u64);
pub struct Hours(pub u64);

pub trait ToSeconds
{
	fn to_seconds(&self) -> u64;
}

impl ToSeconds for Seconds
{
	fn to_seconds(&self) -> u64
	{
		self.0
	}
}

impl ToSeconds for Minutes
{
	#[allow(clippy::arithmetic_side_effects)]
	fn to_seconds(&self) -> u64
	{
		self.0 * 60
	}
}

impl ToSeconds for Hours
{
	#[allow(clippy::arithmetic_side_effects)]
	fn to_seconds(&self) -> u64
	{
		self.0 * 60 * 60
	}
}

impl<T: ToSeconds> Add<T> for Seconds
{
	type Output = Self;

	#[allow(clippy::arithmetic_side_effects)]
	fn add(self, rhs: T) -> Self::Output
	{
		Self(self.0 + rhs.to_seconds())
	}
}
