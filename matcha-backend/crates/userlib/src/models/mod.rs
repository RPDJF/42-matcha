/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 17:33:44 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 21:53:43 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

mod generic;
mod partial;
pub mod repo;
mod user;

pub use generic::{ApiLogUser, ApiReqUser, ApiRespBasicUser};
pub use partial::PartialUser;
pub use user::BasicUser;
