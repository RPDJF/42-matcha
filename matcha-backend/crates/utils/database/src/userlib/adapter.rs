/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   adapter.rs                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 19:44:37 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/08 19:59:02 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::Db;
use sea_orm::ActiveValue::Set;
use sea_orm::entity::prelude::*;
use userlib::errors::GenericUserErrors;
use userlib::models::repo::BasicUserRepo;
use userlib::models::{BasicUser, PartialUser};

use crate::seaorm_get_one;
use crate::userlib::model::ActiveModel;
use crate::userlib::{Entity, Model};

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

	async fn create(&self, user: &BasicUser) -> Result<BasicUser, GenericUserErrors>
	{
		let user_active_model = ActiveModel {
			uuid: Set(user.get_uuid().to_owned()),
			email_address: Set(user.get_email().clone()),
			password: Set(user.get_password().clone()),
			birth_date: Set(user.get_birthday()),
		};

		let ret = user_active_model.insert(&self.db).await.map_err(|_e| {
			println!("{_e}");
			GenericUserErrors::InternalError
		})?;
		Ok(BasicUser::from(ret))
	}

	async fn update(&self, user: &BasicUser) -> Result<BasicUser, GenericUserErrors>
	{
		let user_active_model = ActiveModel {
			uuid: Set(user.get_uuid().to_owned()),
			email_address: Set(user.get_email().clone()),
			password: Set(user.get_password().clone()),
			birth_date: Set(user.get_birthday()),
		};

		let ret = user_active_model.update(&self.db).await.map_err(|_e| {
			println!("{_e}");
			GenericUserErrors::InternalError
		})?;
		Ok(BasicUser::from(ret))
	}

	async fn partial_update(&self, user: PartialUser) -> Result<BasicUser, GenericUserErrors>
	{
		let mut am = ActiveModel {
			uuid: Set(user.uuid),
			..Default::default()
		};

		if let Some(v) = user.email_address {
			am.email_address = Set(v);
		}
		if let Some(v) = user.password {
			am.password = Set(v);
		}
		if let Some(v) = user.birth_date {
			am.birth_date = Set(v);
		}

		let ret = am.update(&self.db).await.map_err(|_e| {
			println!("{_e}");
			GenericUserErrors::InternalError
		})?;
		Ok(BasicUser::from(ret))
	}

	async fn delete_by_id(&self, uuid: &Uuid) -> Result<u64, GenericUserErrors>
	{
		Ok(Entity::delete_by_id(uuid.to_owned())
			.exec(&self.db)
			.await
			.map_err(|_e| {
				println!("{_e}");
				GenericUserErrors::InternalError
			})?
			.rows_affected)
	}

	async fn delete_by_email(&self, email: &str) -> Result<u64, GenericUserErrors>
	{
		Ok(Entity::delete_by_email_address(email)
			.exec(&self.db)
			.await
			.map_err(|_e| {
				println!("{_e}");
				GenericUserErrors::InternalError
			})?
			.rows_affected)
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
