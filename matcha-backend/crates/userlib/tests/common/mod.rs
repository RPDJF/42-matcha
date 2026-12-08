use error_details::ErrorDetails;
use userlib::{
	caches::UserCache,
	creation::generate_new_user,
	errors::GenericUserErrors::{self},
	models::{ApiReqUser, repo::BasicUserRepo},
};

pub async fn send_to_userlib(
	session_id: &str,
	email: &str,
	password: &str,
	datacache: &UserCache,
	db: &impl BasicUserRepo,
) -> Result<String, ErrorDetails<GenericUserErrors>>
{
	let i = ApiReqUser {
		email_address: String::from(email),
		password: String::from(password),
		birth_date: 12,
	};
	generate_new_user(i, datacache, db, session_id).await
}
