/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   adapter.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 19:44:37 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/07 20:04:12 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::Db;
use sea_orm::{ActiveValue::Set, DatabaseBackend, entity::prelude::*};
use userlib::{
	errors::GenericUserErrors,
	models::{BasicUser, PartialUser, repo::BasicUserRepo},
};

use crate::{
	seaorm_get_one,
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

	//TODO:	Eventually, when we're done testing with SQLite, switch to
	//Result<BasicUser, GenericUserErrors>
	async fn create(&self, user: &BasicUser) -> Result<(), GenericUserErrors>
	{
		let user_active_model = ActiveModel {
			uuid: Set(user.get_uuid().to_owned()),
			email_address: Set(user.get_email().clone()),
			password: Set(user.get_password().clone()),
			birth_date: Set(user.get_birthday()),
		};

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
	async fn update(&self, user: &BasicUser) -> Result<(), GenericUserErrors>
	{
		Ok(())
	}
	async fn partial_update(&self, user: &PartialUser) -> Result<(), GenericUserErrors>
	{
		Ok(())
	}
	async fn delete_by_id(&self, uuid: &Uuid) -> Result<(), GenericUserErrors>
	{
		Ok(())
	}
	async fn delete_by_email(&self, email: &str) -> Result<(), GenericUserErrors>
	{
		Ok(())
	}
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
