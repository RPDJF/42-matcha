/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 16:06:06 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 20:27:35 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

mod login;
mod register;
mod validate;

use crate::globals::WebApiState;
use axum::Router;
use axum::routing::{delete, get, patch, post, put};

/// Regosters every GET route for /auth.
pub fn get_routes() -> Router<WebApiState>
{
	Router::new()
}
/// Regosters every POST route for /auth.
pub fn post_routes() -> Router<WebApiState>
{
	Router::new()
		.route("/register", post(register::register))
		.route("/validate", post(validate::validate))
		.route("/login", post(login::login))
}
