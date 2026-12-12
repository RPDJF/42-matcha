/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   user.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/08 20:12:55 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/08 21:11:19 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use error_details::ErrorDetails;

use crate::caches::UserCache;
use crate::errors::{FromUserlibErrors, GenericUserErrors};
use crate::models::ApiRespBasicUser;
use crate::models::repo::BasicUserRepo;

/// # Errors
/// SHUT UP
pub async fn get_user_by_mail(
	email: &str,
	datacache: &UserCache,
	db: &impl BasicUserRepo,
) -> Result<Option<ApiRespBasicUser>, ErrorDetails<GenericUserErrors>>
{
	if let Some(v) = db
		.get_by_email(email)
		.await
		.map_err(ErrorDetails::from_userlib)?
	{
		return Ok(Some(ApiRespBasicUser {
			email_address: v.get_email().to_owned(),
			uuid: v.get_uuid().to_string(),
		}));
	}
	Ok(None)
}

/// # Errors
/// SHUT UP
pub async fn get_user_by_id(
	uuid: &str,
	datacache: &UserCache,
	db: &impl BasicUserRepo,
) -> Result<Option<ApiRespBasicUser>, ErrorDetails<GenericUserErrors>>
{
	let id = uuid::Uuid::parse_str(uuid).map_err(ErrorDetails::from_userlib)?;
	if let Some(v) = db
		.get_by_id(&id)
		.await
		.map_err(ErrorDetails::from_userlib)?
	{
		return Ok(Some(ApiRespBasicUser {
			email_address: v.get_email().to_owned(),
			uuid: v.get_uuid().to_string(),
		}));
	}
	Ok(None)
}
