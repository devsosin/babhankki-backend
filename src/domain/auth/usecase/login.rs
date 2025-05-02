use std::sync::Arc;

use crate::{
    domain::{
        auth::{constants::login::LoginType, dto::request::LoginInfo},
        user::{
            dto::response::UserInfo,
            repository::UserRepository,
            utils::password_hash::{hash_password, hash_password_fixed, verify_password},
        },
    },
    global::errors::CustomError,
};

#[cfg(not(test))]
fn _hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    hash_password(password.as_bytes())
}

#[cfg(test)]
fn _hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    hash_password_fixed(password.as_bytes(), "fixedsaltfortest") // valid base64 string it's crazy
}

pub async fn login<T>(user_repo: &T, login_info: &LoginInfo) -> Result<UserInfo, Arc<CustomError>>
where
    T: UserRepository,
{
    let result = user_repo.get_by_username(login_info.get_username()).await;
    let mut has_profile = false;
    let user;
    if let Err(e) = result {
        user = match login_info.get_login_type() {
            LoginType::Email => Err(e),
            _ => {
                let hashed = hash_password(login_info.get_password().as_bytes()).unwrap();
                let oauth_user = login_info.to_entity(hashed);

                let new_id = user_repo.save_user(oauth_user.clone()).await?;
                Ok(oauth_user.id(new_id).build())
            }
        }?;
    } else {
        let user_result = result.unwrap();
        user = user_result.to_user();
        has_profile = user_result.get_has_profile();
    }

    // 비밀번호 체크
    if !verify_password(user.get_password(), login_info.get_password().as_bytes()).unwrap() {
        return Err(Arc::new(CustomError::ValidationError(
            "Password".to_string(),
        )));
    }

    Ok(user.to_info(has_profile))
}
