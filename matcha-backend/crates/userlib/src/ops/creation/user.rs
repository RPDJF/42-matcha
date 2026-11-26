/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   user.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/22 00:08:44 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/29 18:03:39 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use core::str;

use crate::caches::UserCache;
use crate::errors::{FromUserlibErrors, GenericUserErrors};
use crate::models::repo::BasicUserRepo;
use crate::models::{ApiReqUser, ApiRespBasicUser, BasicUser};
use datacache::Minutes;
use error_details::ErrorDetails;
use logger::Logger;
use rand::RngExt;

static ASCII_ZERO: u8 = 48;

// TODO: extract this to caches/usercache
/// Inserts a validated user into the `DataCache` alongside its validation code in
/// a tuple. The `session_id` is used as the key for the `DataCache`
/// # Result
/// Returns: A string containing the 6-digit one time validation code.
/// # Errors
/// Returns an `ErrorDetails` containing the details of the error that has
/// occurred.
pub fn insert_into_hashmap(
	new_user: BasicUser,
	datacache: &UserCache,
	session_id: &str,
) -> Result<String, ErrorDetails<GenericUserErrors>>
{
	let mut vec: [u8; 6] = [0; 6];
	let mut rng = rand::rng();
	let str: String;

	// See the Safety comment below
	#[allow(clippy::arithmetic_side_effects)]
	for item in &mut vec {
		*item = rng.random_range(0..10) + ASCII_ZERO;
	}

	// Safety:
	// rng.random_range(0..10) always produces a number between 0 and 9.
	// nbr + 48 will always yield a number between 48 and 57.
	unsafe {
		str = String::from(str::from_utf8_unchecked(&vec));
	}

	let otp_and_user = (str.clone(), new_user);

	// TODO: check pending duplicates
	match datacache.insert(
		&String::from(session_id),
		&otp_and_user,
		(None, Some(Minutes(5)), None),
	) {
		Ok(()) => Ok(str),
		Err(val) => Err(ErrorDetails::from_userlib(val)),
	}
}

/// Validates a user creation requests and inserts it into the `DataCache` for
/// further validation.
/// # Result
/// Returns: A string containing the 6-digit one time validation code.
/// # Errors
/// Returns an `ErrorDetails` containing the details of the error that has
/// occurred.
pub async fn generate_new_user(
	payload: ApiReqUser,
	datacache: &UserCache,
	db: &impl BasicUserRepo,
	session_id: &str,
) -> Result<String, ErrorDetails<GenericUserErrors>>
{
	if db
		.exists_mail(&payload.email_address)
		.await
		.map_err(ErrorDetails::from_userlib)?
	{
		return Err(ErrorDetails::from_userlib(GenericUserErrors::AddressInUse));
	}

	match BasicUser::from_api_user(payload) {
		Ok(val) => Ok(insert_into_hashmap(val, datacache, session_id)?),
		Err(error) => match error {
			GenericUserErrors::PasswordError(validator) => Err(ErrorDetails::from_userlib((
				GenericUserErrors::PasswordInvalid,
				validator,
			))),
			_ => Err(ErrorDetails::from_userlib(error)),
		},
	}
}

// TODO: extract this to caches/usercache
/// Retrieves a user from the `DataCache`.
/// # Result
/// Returns: The user when found and with a matching `otp`.
/// # Errors
/// Returns an `ErrorDetails` containing the details of the error that has
/// occurred.
pub fn get_user_from_hash(
	otp: &str,
	id: &str,
	datacache: &UserCache,
) -> Result<BasicUser, ErrorDetails<GenericUserErrors>>
{
	match datacache.get(&String::from(id)) {
		Ok(val) => {
			if otp == val.0 {
				//TODO: Delete the entry at this point.
				return Ok(val.1);
			}
			Err(ErrorDetails::from_userlib(GenericUserErrors::IncorrectOTP))
		}
		Err(e) => Err(ErrorDetails::from_userlib(e)),
	}
}

/// Validates a new user with its `session_id` and `otp`.
/// # Result
/// Returns: The user when found and with a matching `otp`.
/// # Errors
/// Returns an `ErrorDetails` containing the details of the error that has
/// occurred.
pub async fn validate_new_user(
	otp: &str,
	datacache: &UserCache,
	db: &impl BasicUserRepo,
	session_id: &str,
) -> Result<ApiRespBasicUser, ErrorDetails<GenericUserErrors>>
{
	// db.create already checks if there is a collision in the database
	// and returns an AddressInUse if it already exists.
	match get_user_from_hash(otp, session_id, datacache) {
		Ok(val) => {
			db.create(&val).await.map_err(ErrorDetails::from_userlib)?;
			Ok(ApiRespBasicUser {
				email_address: val.get_email().clone(),
				uuid: val.get_uuid().to_string(),
			})
		}
		Err(e) => Err(e),
	}
}
