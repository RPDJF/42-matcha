/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   adapter.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 19:44:37 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 22:36:23 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::Db;
use sea_orm::{ActiveValue::Set, entity::prelude::*};
use userlib::{
	errors::GenericUserErrors,
	models::{BasicUser, repo::BasicUserRepo},
};

use crate::userlib::{Entity, Model, model::ActiveModel};

#[async_trait::async_trait]
impl BasicUserRepo for Db
{
	// async fn get_by_id(&self, uuid: &Uuid) -> Result<Option<BasicUser>, GenericUserErrors> {}
	// async fn get_by_email(&self, email: &str) -> Result<Option<BasicUser>, GenericUserErrors> {}
	// async fn exists_id(&self, uuid: Uuid) -> Result<bool, GenericUserErrors> {}
	// async fn exists_mail(&self, email: String) -> Result<bool, GenericUserErrors> {}
	async fn create(&self, user: &BasicUser) -> Result<(), GenericUserErrors>
	{
		let user_active_model = ActiveModel {
			uuid: Set(user.get_uuid().to_owned()),
			email_address: Set(user.get_email().clone()),
			password: Set(user.get_password().clone()),
			birth_date: Set(user.get_birthday()),
		};

		//TODO: return BasicUser::from<Model>
		let _tx = Entity::insert(user_active_model)
			.exec(&self.db)
			.await
			.map_err(|_e| GenericUserErrors::InternalError)?;
		// let _ret = user_active_model
		// 	.insert(&self.db)
		// 	.await
		// 	.map_err(|_e| GenericUserErrors::InternalError)?;
		Ok(())
	}
	// async fn update(&self, user: BasicUser) -> Result<bool, GenericUserErrors> {}
	// async fn partial_update(&self, user: PartialUser) -> Result<bool, GenericUserErrors> {}
	// async fn delete_by_id(&self, uuid: Uuid) -> Result<Option<BasicUser>, GenericUserErrors> {}
	// async fn delete_by_email(&self, email: String) -> Result<Option<BasicUser>, GenericUserErrors>
	// {
	// }
}

impl From<Model> for BasicUser
{
	fn from(value: Model) -> Self
	{
		Self::from_valid_data(
			value.uuid,
			value.email_address,
			value.password,
			value.birth_date,
		)
	}
}
