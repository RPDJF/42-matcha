/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   sqlite_macros.rs                                   :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/01 01:13:39 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/01 20:55:00 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

// We allow cast sign loss here because this macro is purely used in testing,
// while in production it is not allowed.
// This is a workaround for the sqlx-sqlite backend which doesn't like u64.

/// Creates `BasicUser` from valid data. In debug mode, casts `birth_date` "as u64".
#[macro_export]
#[cfg(debug_assertions)]
macro_rules! from_model_to_user {
	($uuid: expr, $eaddr: expr, $passwd: expr, $bday: expr) => {
		#[allow(clippy::cast_sign_loss)]
		#[allow(clippy::as_conversions)]
		Self::from_valid_data($uuid, $eaddr, $passwd, $bday as u64)
	};
}

/// Creates BasicUser from valid data.
#[macro_export]
#[cfg(not(debug_assertions))]
macro_rules! from_model_to_user {
	($uuid: expr, $eaddr: expr, $passwd: expr, $bday: expr) => {
		Self::from_valid_data($uuid, $eaddr, $passwd, $bday)
	};
}

/// Creates an `ActiveModel` from the given data. In debug mode, casts `birth_date` "as u64".
#[macro_export]
#[cfg(debug_assertions)]
macro_rules! create_active_model {
	($actname: expr, $uuid: expr, $eaddr: expr, $passwd: expr, $bday: expr) => {
		$actname = ActiveModel {
			uuid: Set($uuid),
			email_address: Set($eaddr),
			password: Set($passwd),
			#[allow(clippy::cast_sign_loss)]
			#[allow(clippy::as_conversions)]
			#[allow(clippy::cast_possible_wrap)]
			birth_date: Set($bday as i64),
		}
	};
}

/// Creates an `ActiveModel` from the given data.
#[macro_export]
#[cfg(not(debug_assertions))]
macro_rules! create_active_model {
	($actname: expr, $uuid: expr, $eaddr: expr, $passwd: expr, $bday: expr) => {
		$actname = ActiveModel {
			uuid: Set($uuid),
			email_address: Set($eaddr),
			password: Set($passwd),
			birth_date: Set($bday),
		}
	};
}
