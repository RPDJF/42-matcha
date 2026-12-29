/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   lib.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/23 02:33:34 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/29 19:44:39 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use crate::time::{Seconds, ToSeconds};
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::errors::DatacacheError;

pub mod errors;

pub mod time;

/// Item entry in cache.
#[derive(Clone)]
struct CacheEntry<T>
{
	/// The item itself.
	pub data: T,
	/// The item's insertion timestamp.
	pub crttime: u64,
	/// Pre-computed expiry timestamp.
	pub exptime: u64,
}

/// The datacache itself, a Hash Map of Key-Value pairs.
/// Hidden behind an Atomic Reference Counter for longevity, and
/// a `ReadWrite` Lock for concurrency.
#[derive(Default, Clone)]
pub struct DataCache<K, V>
{
	data: Arc<RwLock<HashMap<K, CacheEntry<V>>>>,
}

// TODO:	Self-deleting items after exptime + 30s have passed.

#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::arithmetic_side_effects)]
#[allow(clippy::as_conversions)]
impl<K: Eq + Hash + Clone, V: Clone> DataCache<K, V>
{
	#[must_use]
	pub fn new() -> Self
	{
		Self {
			data: Arc::new(RwLock::new(HashMap::new())),
		}
	}

	fn retrieve(&self, key: &K) -> Result<CacheEntry<V>, DatacacheError>
	{
		let rlock = self.data.read();
		let stamp = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs();

		match rlock {
			Ok(ref map) => {
				if let Some(result) = map.get(key) {
					if stamp > result.exptime {
						return Err(DatacacheError::EntryExpired);
					}
					return Ok(result.to_owned());
				}
			}
			Err(_) => return Err(DatacacheError::LockError),
		}
		drop(rlock);
		Err(DatacacheError::EntryNotFound)
	}

	/// Retrieves an item from the datacache.
	/// # Errors
	/// Returns a `DatacacheError` containing a desctiption of the error that
	/// occurred.
	pub fn get(&self, key: &K) -> Result<V, DatacacheError>
	{
		Ok(self.retrieve(key)?.data)
	}

	/// Inserts an item into the datacache.
	/// # Errors
	/// Returns a `DatacacheError` containing a desctiption of the error that
	/// occurred.
	pub fn insert(
		&self,
		key: &K,
		value: &V,
		expire_in: &impl ToSeconds,
	) -> Result<(), DatacacheError>
	{
		let stamp = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs();

		let new_table = CacheEntry {
			data: value.to_owned(),
			crttime: stamp,
			exptime: stamp + expire_in.to_seconds(),
		};

		let wlock = self.data.write();

		wlock.map_or(Err(DatacacheError::LockError), |mut map| {
			map.insert(key.to_owned(), new_table);
			Ok(())
		})
	}

	/// Gets the remaining time left of an item in the `DataCache`, in `Seconds`.
	/// # Errors
	/// Returns a `DatacacheError` containing a desctiption of the error that
	/// occurred.
	pub fn get_time_left(&self, key: &K) -> Result<Seconds, DatacacheError>
	{
		let stamp = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs();
		Ok(Seconds(self.retrieve(key)?.exptime - stamp))
	}

	/// Gets the total lifetime of an item in the `DataCache`, in `Seconds`.
	/// # Errors
	/// Returns a `DatacacheError` containing a desctiption of the error that
	/// occurred.
	pub fn get_total_delay(&self, key: &K) -> Result<Seconds, DatacacheError>
	{
		let item = self.retrieve(key)?;
		Ok(Seconds(item.exptime - item.crttime))
	}
}

#[cfg(test)]
mod tests;
