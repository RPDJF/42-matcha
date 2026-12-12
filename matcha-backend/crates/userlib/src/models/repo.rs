/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   repo.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/30 18:20:40 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/08 19:50:27 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use async_trait;
use uuid::Uuid;

use crate::errors::GenericUserErrors;
use crate::models::{BasicUser, PartialUser};

#[async_trait::async_trait]
pub trait BasicUserRepo: Send + Sync
{
	/// Gets a User by their UUID from the Database.
	/// # Returns
	/// - An Option containing the user if it exists, or None if it doesnt.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn get_by_id(&self, uuid: &Uuid) -> Result<Option<BasicUser>, GenericUserErrors>;

	/// Gets a User by their E-mail from the Database.
	/// # Returns
	/// - An Option containing the user if it exists, or None if it doesnt.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn get_by_email(&self, email: &str) -> Result<Option<BasicUser>, GenericUserErrors>;

	/// Checks if a user exists with that UUID.
	/// # Returns
	/// - A 'true' boolean if they exist, or 'false' if they do not.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn exists_id(&self, uuid: &Uuid) -> Result<bool, GenericUserErrors>;

	/// Checks if a user exists with that E-mail.
	/// # Returns
	/// - A 'true' boolean if they exist, or 'false' if they do not.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn exists_mail(&self, email: &str) -> Result<bool, GenericUserErrors>;

	/// Creates a new user.
	/// # Returns
	/// - Nothing on success.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn create(&self, user: &BasicUser) -> Result<BasicUser, GenericUserErrors>;

	/// Performs a complete update on a user.
	/// # Returns
	/// - Nothing on success.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn update(&self, user: &BasicUser) -> Result<BasicUser, GenericUserErrors>;

	/// Performs a partial update on a user.
	/// # Returns
	/// - Nothing on success.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn partial_update(&self, user: PartialUser) -> Result<BasicUser, GenericUserErrors>;

	/// PERMANENTLY deletes a user, using its `uuid` as identifier.
	/// # Returns
	/// - Nothing on success.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn delete_by_id(&self, uuid: &Uuid) -> Result<u64, GenericUserErrors>;

	/// PERMANENTLY deletes a user, using its `email` as identifier.
	/// # Returns
	/// - Nothing on success.
	/// # Errors
	/// - A `GenericUserErrors` enum defining what went wrong.
	async fn delete_by_email(&self, email: &str) -> Result<u64, GenericUserErrors>;
}
