/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   user.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/22 00:08:44 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 17:52:32 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use core::str;

use crate::{
	caches::UserCache,
	errors::{FromUserlibErrors, GenericUserErrors},
	models::{
		generic::{ApiReqUser, ApiRespBasicUser},
		user::BasicUser,
	},
};
use datacache::Seconds;
use error_details::ErrorDetails;
use rand::RngExt;

static ASCII_ZERO: u8 = 48;

/// Inserts a validated user into the `DataCache` alongside its validation code in
/// a tuple. The `session_id` is used as the key for the `DataCache`
/// # Result
/// Returns: A string containing the 6-digit one time validation code.
/// # Errors
/// Returns an `ErrorDetails` containing the details of the error that has
/// occurred.
fn insert_into_hashmap(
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

	//FIXME: DELETE THIS ONCE WE'RE DONE WITH ARGON2
	println!("{}", new_user.get_password());
	let otp_and_user = (str.clone(), new_user);

	// TODO: check pending duplicates
	match datacache.insert(&String::from(session_id), &otp_and_user, &Seconds(5 * 60)) {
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
pub fn generate_new_user(
	payload: ApiReqUser,
	datacache: &UserCache,
	session_id: &str,
) -> Result<String, ErrorDetails<GenericUserErrors>>
{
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

/// Retrieves a user from the `DataCache`.
/// # Result
/// Returns: The user when found and with a matching `otp`.
/// # Errors
/// Returns an `ErrorDetails` containing the details of the error that has
/// occurred.
fn get_user_from_hash(
	otp: &str,
	id: &str,
	datacache: &UserCache,
) -> Result<BasicUser, ErrorDetails<GenericUserErrors>>
{
	match datacache.get(&String::from(id)) {
		Ok(val) => {
			if otp == val.0 {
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
//pub async fn validate_new_user(
pub fn validate_new_user(
	otp: &str,
	datacache: &UserCache,
	session_id: &str,
) -> Result<ApiRespBasicUser, ErrorDetails<GenericUserErrors>>
{
	match get_user_from_hash(otp, session_id, datacache) {
		Ok(val) => Ok(ApiRespBasicUser {
			email_address: val.get_email().clone(),
			uuid: val.get_uuid().to_string(),
		}),
		Err(e) => Err(e),
	}
	// FIXME: This SHOULD NOT be in Userlib, this should be abstracted away
	// in its own module!
	// let user_active_model = user.into_active_model();
	// let tx = BasicUserEntity::insert(user_active_model)
	// 	.exec(db)
	// 	.await
	// 	.map_err(|_e| {
	// 		ErrorDetails::from_userlib_details(
	// 			GenericUserErrors::DatabaseInsertFailed,
	// 			&format!("{}", GenericUserErrors::DatabaseInsertFailed),
	// 		)
	// 	})?;
}
