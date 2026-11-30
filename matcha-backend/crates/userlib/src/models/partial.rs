/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   partial.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 18:51:49 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 19:47:24 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use uuid::Uuid;

pub struct PartialUser
{
	uuid: Uuid,
	email_address: Option<String>,
	password: Option<String>,
	birth_date: Option<u64>,
}
