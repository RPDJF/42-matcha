/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   model.rs                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 19:44:30 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/01 01:03:29 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, Eq, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "BasicUser")]
pub struct Model
{
	#[sea_orm(primary_key, auto_increment = false)]
	pub uuid: Uuid,

	#[sea_orm(unique)]
	pub email_address: String,

	pub password: String,

	#[cfg(debug_assertions)]
	pub birth_date: i64,
	#[cfg(not(debug_assertions))]
	pub birth_date: u64,
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {}
