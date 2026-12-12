/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   user.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/08 20:12:55 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 22:38:06 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use error_details::ErrorDetails;

use crate::caches::UserCache;
use crate::creation::insert_into_hashmap;
use crate::errors::{FromUserlibErrors, GenericUserErrors};
use crate::models::repo::BasicUserRepo;
use crate::models::{ApiLogUser, ApiRespBasicUser, BasicUser};

/// # Errors
/// SHUT UP
pub async fn get_user_by_mail(
	email: &str,
	db: &impl BasicUserRepo,
) -> Result<Option<BasicUser>, ErrorDetails<GenericUserErrors>>
{
	if let Some(v) = db
		.get_by_email(email)
		.await
		.map_err(ErrorDetails::from_userlib)?
	{
		return Ok(Some(v));
	}
	Ok(None)
}

/// # Errors
/// SHUT UP
pub async fn get_user_by_id(
	uuid: &str,
	db: &impl BasicUserRepo,
) -> Result<Option<BasicUser>, ErrorDetails<GenericUserErrors>>
{
	let id = uuid::Uuid::parse_str(uuid).map_err(ErrorDetails::from_userlib)?;
	if let Some(v) = db
		.get_by_id(&id)
		.await
		.map_err(ErrorDetails::from_userlib)?
	{
		return Ok(Some(v));
	}
	Ok(None)
}

/// Checks if the user attempting to log in exists,
/// then validates its password and inserts it into the `DataCache` for further validation.
/// # Result
/// Returns: A string containing the 6-digit one time validation code.
/// # Errors
/// Returns an `ErrorDetails` containing the details of the error that has
/// occurred.
pub async fn log_user_in(
	logging_user: &ApiLogUser,
	datacache: &UserCache,
	db: &impl BasicUserRepo,
	session_id: &str,
) -> Result<String, ErrorDetails<GenericUserErrors>>
{
	let user = get_user_by_mail(&logging_user.email_address, db).await?;

	user.map_or_else(
		|| {
			Err(ErrorDetails::from_userlib(
				GenericUserErrors::AccountNotFound,
			))
		},
		|val| {
			val.check_password(&logging_user.password)
				.map_err(ErrorDetails::from_userlib)?;
			insert_into_hashmap(val, datacache, session_id)
		},
	)
}

// pub async fn validate_login(
// 	email: &str,
// 	datacache: &UserCache,
// 	db: &impl BasicUserRepo,
// ) -> Result<BasicUser, ErrorDetails<GenericUserErrors>>
// {
// }
