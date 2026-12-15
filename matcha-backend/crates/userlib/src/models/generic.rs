/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   generic.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 23:30:01 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/15 14:55:30 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use serde::{Deserialize, Serialize};

/// Represents a basic, freshly recieved user.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiReqUser
{
	/// The user's email address.
	pub email_address: String,
	/// The user's encrypted password.
	pub password: String,
	/// The user's birth date.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub birth_date: Option<u64>,
}

/// Represents a user who has been freshly created but stripped of private data.
#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiRespBasicUser
{
	/// The user's email address.
	pub email_address: String,
	/// The user's unique identifier.
	pub uuid: String,
}

pub trait HasUuid: Clone + Serialize
{
	fn get_uid(&self) -> &String;
}

impl HasUuid for ApiRespBasicUser
{
	fn get_uid(&self) -> &String
	{
		&self.uuid
	}
}
