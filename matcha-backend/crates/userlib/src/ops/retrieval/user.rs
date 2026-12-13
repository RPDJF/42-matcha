/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   user.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/08 20:12:55 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/13 19:26:40 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use error_details::ErrorDetails;

use crate::caches::UserCache;
use crate::creation::{get_user_from_hash, insert_into_hashmap};
use crate::errors::{FromUserlibErrors, GenericUserErrors};
use crate::models::repo::BasicUserRepo;
use crate::models::{ApiReqUser, ApiRespBasicUser, BasicUser};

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
pub async fn check_credentials(
	req_user: &ApiReqUser,
	datacache: &UserCache,
	db: &impl BasicUserRepo,
	session_id: &str,
) -> Result<String, ErrorDetails<GenericUserErrors>>
{
	let user = get_user_by_mail(&req_user.email_address, db).await?;

	user.map_or_else(
		|| {
			Err(ErrorDetails::from_userlib(
				GenericUserErrors::InvalidCredentials,
			))
		},
		|val| {
			val.check_password(&req_user.password)
				.map_err(ErrorDetails::from_userlib)?;
			insert_into_hashmap(val, datacache, session_id)
		},
	)
}

// Allow for now as we are not doing any operation, but we will be getting a
// MatchaUser later down the line.
#[allow(clippy::unused_async)]
/// Validates the login attempt from a user by checking if their otp code is
/// correct in accordance with their `session_id`
/// # Returns
/// SHOULD return a full-on `MatchaUser`, does not for now.
/// # Errors
/// Returns an `ErrorDetails` containing the details of the error that has
/// occurred.
pub async fn validate_login(
	otp: &str,
	datacache: &UserCache,
	db: &impl BasicUserRepo,
	session_id: &str,
) -> Result<ApiRespBasicUser, ErrorDetails<GenericUserErrors>>
{
	match get_user_from_hash(otp, session_id, datacache) {
		Ok(val) => {
			// TODO: get rest of user from business.
			// This should be a full MatchaUser!
			Ok(ApiRespBasicUser {
				email_address: val.get_email().clone(),
				uuid: val.get_uuid().to_string(),
			})
		}
		Err(e) => Err(e),
	}
}
