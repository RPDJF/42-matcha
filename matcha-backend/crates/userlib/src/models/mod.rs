/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/06/21 17:33:44 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/15 01:13:03 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

mod generic;
mod partial;
pub mod repo;
mod user;

pub use generic::{ApiReqUser, ApiRespBasicUser, HasUuid};
pub use partial::PartialUser;
pub use user::BasicUser;
