/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 18:57:46 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/01 20:15:12 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

mod adapter;

#[allow(clippy::empty_enums)]
#[allow(clippy::unused_async_trait_impl)]
mod model;

#[macro_use]
pub mod sqlite_macros;
#[macro_use]
pub mod insert_macros;

pub use model::{Entity, Model};
