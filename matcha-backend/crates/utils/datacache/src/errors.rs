/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   errors.rs                                          :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/24 20:28:23 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 00:30:23 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use core::fmt;

/// Errors are manually implemented in order to reduce dependency on other
/// crates. We are trying to make this crate depend on nothing but the
/// standard library.

#[derive(Clone, Debug)]
pub enum DatacacheError
{
	EntryExpired,
	LockError,
	EntryNotFound,
	EntryExists,
	TooManyEntries,
}

impl fmt::Display for DatacacheError {}
