/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   httpresponse.rs                                    :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 19:58:50 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 19:59:55 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::errors::ErrorTypes;
use serde::{Deserialize, Serialize};

/// Create trait `ResponseData` which requires Clone and Serialize.
pub trait ResponseData: Clone + Serialize {}
/// Blanket trait application over that implements Serialize and Clone.
impl<T: Serialize + Clone> ResponseData for T {}

/// Normalized `HTTPResponse` struct.
#[derive(Serialize)]
pub struct HTTPResponse<'a, T>
{
	/// The origin of the data field. Absent if it's an error.
	#[serde(skip_serializing_if = "Option::is_none")]
	origin: Option<&'a str>,

	/// The data sent from the webapi. Absent if it's an error.
	#[serde(skip_serializing_if = "Option::is_none")]
	data: Option<T>,

	/// The Error field in case of an error. Absent if it's valid data.
	#[serde(skip_serializing_if = "Option::is_none")]
	error: Option<ErrorTypes>,
}

/// We force instanciation of `HTTPResponse` only through ok and error
/// as a way to make sure `HTTPResponse` can be only one of both.
impl<'a, T: ResponseData> HTTPResponse<'a, T>
{
	/// Builds an `HTTPResponse` form valid data. Sets error to None.
	pub const fn new(data: T, origin: &'a str) -> Self
	{
		Self {
			origin: Some(origin),
			data: Some(data),
			error: None,
		}
	}

	/// Builds an `HTTPResponse` form an error. Sets origin and data to None.
	pub const fn err(details: ErrorTypes) -> Self
	{
		Self {
			origin: None,
			data: None,
			error: Some(details),
		}
	}
}
