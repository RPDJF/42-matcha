/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   adapter.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 19:44:37 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/01 20:50:20 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::{Db, create_active_model};
use sea_orm::{ActiveValue::Set, DatabaseBackend, entity::prelude::*};
use userlib::{
	errors::GenericUserErrors,
	models::{BasicUser, repo::BasicUserRepo},
};

use crate::{
	from_model_to_user, seaorm_get_one,
	userlib::{Entity, Model, model::ActiveModel},
};

#[async_trait::async_trait]
impl BasicUserRepo for Db
{
	async fn get_by_id(&self, uuid: &Uuid) -> Result<Option<BasicUser>, GenericUserErrors>
	{
		let result = seaorm_get_one!(Entity::find_by_id, *uuid, &self.db, |_e| {
			println!("{_e}");
			GenericUserErrors::InternalError
		});
		Ok(result.map(BasicUser::from))
	}

	async fn get_by_email(&self, email: &str) -> Result<Option<BasicUser>, GenericUserErrors>
	{
		let result = seaorm_get_one!(Entity::find_by_email_address, email, &self.db, |_e| {
			println!("{_e}");
			GenericUserErrors::InternalError
		});
		Ok(result.map(BasicUser::from))
	}

	async fn exists_id(&self, uuid: &Uuid) -> Result<bool, GenericUserErrors>
	{
		let result = seaorm_get_one!(Entity::find_by_id, *uuid, &self.db, |_e| {
			println!("{_e}");
			GenericUserErrors::InternalError
		});
		Ok(result.map(BasicUser::from).is_some())
	}

	async fn exists_mail(&self, email: &str) -> Result<bool, GenericUserErrors>
	{
		let result = seaorm_get_one!(Entity::find_by_email_address, email, &self.db, |_e| {
			println!("{_e}");
			GenericUserErrors::InternalError
		});
		Ok(result.map(BasicUser::from).is_some())
	}

	async fn create(&self, user: &BasicUser) -> Result<(), GenericUserErrors>
	{
		let user_active_model: ActiveModel;

		create_active_model!(
			user_active_model,
			user.get_uuid().to_owned(),
			user.get_email().clone(),
			user.get_password().clone(),
			user.get_birthday()
		);

		match self.db.get_database_backend() {
			DatabaseBackend::Sqlite => {
				let _tx = Entity::insert(user_active_model)
					.exec(&self.db)
					.await
					.map_err(|_e| GenericUserErrors::InternalError)?;
			}
			_ => {
				let _ret = user_active_model.insert(&self.db).await.map_err(|_e| {
					println!("{_e}");
					GenericUserErrors::InternalError
				})?;
			}
		}
		Ok(())
	}
	// async fn update(&self, user: BasicUser) -> Result<bool, GenericUserErrors> {}
	// async fn partial_update(&self, user: PartialUser) -> Result<bool, GenericUserErrors> {}
	// async fn delete_by_id(&self, uuid: Uuid) -> Result<Option<BasicUser>, GenericUserErrors> {}
	// async fn delete_by_email(&self, email: String) -> Result<Option<BasicUser>, GenericUserErrors> {}
}

impl From<Model> for BasicUser
{
	fn from(value: Model) -> Self
	{
		from_model_to_user!(
			value.uuid,
			value.email_address,
			value.password,
			value.birth_date
		)
	}
}
