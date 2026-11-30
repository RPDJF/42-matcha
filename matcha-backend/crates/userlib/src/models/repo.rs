/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   repo.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 18:20:40 by fclivaz           #+#    #+#             */
/*   Updated: 2026/11/30 22:36:34 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use async_trait;
use uuid::Uuid;

use crate::{
	errors::GenericUserErrors,
	models::{BasicUser, PartialUser},
};

#[async_trait::async_trait]
pub trait BasicUserRepo: Send + Sync
{
	// async fn get_by_id(&self, uuid: &Uuid) -> Result<Option<BasicUser>, GenericUserErrors>;
	// async fn get_by_email(&self, email: &str) -> Result<Option<BasicUser>, GenericUserErrors>;
	// async fn exists_id(&self, uuid: &Uuid) -> Result<bool, GenericUserErrors>;
	// async fn exists_mail(&self, email: &str) -> Result<bool, GenericUserErrors>;
	async fn create(&self, user: &BasicUser) -> Result<(), GenericUserErrors>;
	// async fn update(&self, user: &BasicUser) -> Result<(), GenericUserErrors>;
	// async fn partial_update(&self, user: &PartialUser) -> Result<bool, GenericUserErrors>;
	// async fn delete_by_id(&self, uuid: &Uuid) -> Result<Option<BasicUser>, GenericUserErrors>;
	// async fn delete_by_email(&self, email: &str) -> Result<Option<BasicUser>, GenericUserErrors>;
}
