/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 17:33:44 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 19:46:34 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

mod generic;
mod partial;
pub mod repo;
mod user;

pub use generic::{ApiReqUser, ApiRespBasicUser};
pub use partial::PartialUser;
pub use user::BasicUser;
