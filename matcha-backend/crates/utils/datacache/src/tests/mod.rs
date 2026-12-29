use crate::time::*;
use std::thread::sleep;
use std::time::Duration;

use super::*;

#[derive(Clone)]
struct User
{
	pub name: &'static str,
	pub age: i32,
}

#[test]
fn insert_in_map()
{
	let cache = DataCache::new();
	let user = User {
		name: "John",
		age: 69,
	};
	let key = String::from("Hi");
	cache.insert(&key, &user, &Seconds(10)).unwrap();

	let ret = cache.get(&key).unwrap();

	assert_eq!(ret.name, "John");
	assert_eq!(ret.age, 69);
}

#[test]
fn get_with_wrong_key() -> Result<(), String>
{
	let cache = DataCache::new();
	let user = User {
		name: "John",
		age: 69,
	};
	let key = String::from("Hi");
	let wrkey = String::from("Ho");

	cache.insert(&key, &user, &Seconds(10)).unwrap();

	let ret = cache.get(&wrkey);
	match ret {
		Ok(_) => return Err(String::from("Error! Got data back!")),
		Err(_) => println!("Missed user, good."),
	}
	Ok(())
}

#[test]
fn your_taking_too_long() -> Result<(), String>
{
	let cache = DataCache::new();
	let user = User {
		name: "John",
		age: 69,
	};
	let key = String::from("Hi");

	cache.insert(&key, &user, &Seconds(0)).unwrap();

	let duration = Duration::new(1, 0);
	sleep(duration);

	let ret = cache.get(&key);
	match ret {
		Ok(_) => return Err(String::from("Error! Got data back!")),
		Err(_) => println!("Missed user, good."),
	}
	Ok(())
}

#[test]
#[allow(clippy::panic_in_result_fn)]
fn add_a_buncha_tings()
{
	let secs_to_wait = 3;
	let cache = DataCache::new();
	let user = User {
		name: "John",
		age: 69,
	};
	let key1 = String::from("Hi");
	let key2 = String::from("Hi2");
	let key3 = String::from("Hi3");

	let added = Seconds(12) + Minutes(36) + Hours(52);
	let addedsecs = Seconds(12) + Seconds(36) + Seconds(105_200);
	let addedhours = Seconds(12) + Hours(36);

	assert_eq!(added.to_seconds(), 189_372);
	assert_eq!(addedsecs.to_seconds(), 105_248);
	assert_eq!(addedhours.to_seconds(), 129_612);

	cache.insert(&key1, &user, &added).unwrap();
	cache.insert(&key2, &user, &addedsecs).unwrap();
	cache.insert(&key3, &user, &addedhours).unwrap();

	let duration = Duration::new(secs_to_wait, 0);
	sleep(duration);

	let delay = cache.get_time_left(&key1).unwrap();
	let delaysecs = cache.get_time_left(&key2).unwrap();
	let delayhours = cache.get_time_left(&key3).unwrap();

	assert_eq!(delay.to_seconds(), added.to_seconds() - secs_to_wait);
	assert_eq!(
		delaysecs.to_seconds(),
		addedsecs.to_seconds() - secs_to_wait
	);
	assert_eq!(
		delayhours.to_seconds(),
		addedhours.to_seconds() - secs_to_wait
	);

	let delta = cache.get_total_delay(&key1).unwrap();
	let deltasecs = cache.get_total_delay(&key2).unwrap();
	let deltahours = cache.get_total_delay(&key3).unwrap();

	assert_eq!(delta.to_seconds(), added.to_seconds());
	assert_eq!(deltasecs.to_seconds(), addedsecs.to_seconds());
	assert_eq!(deltahours.to_seconds(), addedhours.to_seconds());
}
