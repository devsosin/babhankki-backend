use serde::{Deserialize, Serialize};

use crate::domain::{auth::constants::login::LoginType, user::entity::User};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct LoginInfo {
    username: String,
    password: String,
    login_type: LoginType,
    email: Option<String>,
    access_token: Option<String>,
}

impl LoginInfo {
    pub fn new(
        username: String,
        password: String,
        login_type: LoginType,
        email: Option<String>,
        access_token: Option<String>,
    ) -> Self {
        Self {
            username,
            password,
            login_type,
            email,
            access_token,
        }
    }

    pub fn get_login_type(&self) -> &LoginType {
        &self.login_type
    }

    pub fn get_username(&self) -> &str {
        &self.username
    }

    pub fn get_password(&self) -> &str {
        &self.password
    }

    pub fn get_email(&self) -> &Option<String> {
        &self.email
    }

    pub fn get_access_token(&self) -> &Option<String> {
        &self.access_token
    }

    pub fn to_entity(&self, hashed_password: String) -> User {
        User::new(
            self.username.to_string(),
            hashed_password,
            self.email.as_ref().unwrap().to_string(),
            self.login_type.to_string(),
        )
    }
}
