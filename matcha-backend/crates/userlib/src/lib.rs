/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   lib.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/12 23:26:56 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/12 23:26:57 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

pub mod caches;
mod env;
pub mod errors;
pub mod models;
mod ops;

pub use env::UserlibEnvVars;
pub use ops::{creation, deletion, retrieval, updating};
