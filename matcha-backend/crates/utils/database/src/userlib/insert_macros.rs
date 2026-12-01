/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   insert_macros.rs                                   :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/01 20:16:11 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/01 20:56:11 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

/// Uses the first argument as a function to search for the second argument in
/// the database given as third argument. Takes an error closure or an enum
/// member as `map_err`.
#[macro_export]
macro_rules! seaorm_get_one {
	($get_func: path, $to_get: expr, $db: expr, $err_fn: expr) => {
		$get_func($to_get).one($db).await.map_err($err_fn)?
	};
	($get_func: path, $to_get: expr, $db: expr, $err_code: path) => {
		$get_func($to_get).one($db).await.map_err(|_e| $err_code)?
	};
}
