/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   partial.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 18:51:49 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/08 19:34:09 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use uuid::Uuid;

pub struct PartialUser
{
	pub uuid: Uuid,
	pub email_address: Option<String>,
	pub password: Option<String>,
	pub birth_date: Option<u64>,
}
