use serde::{Deserialize, Serialize};

use crate::domain::auth::constants::login::LoginType;

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct UserInfo {
    id: i64,
    login_type: LoginType,
    username: String,
    email: String, // masking
    nickname: String,
    phone: Option<String>, // masking
    is_admin: bool,
}

impl UserInfo {
    pub fn new(
        id: i64,
        username: String,
        email: String, // masking
        nickname: String,
        login_type: LoginType,
        phone: Option<String>, // masking
        is_admin: bool,
    ) -> Self {
        Self {
            id,
            username,
            email,
            nickname,
            login_type,
            phone,
            is_admin,
        }
    }

    pub fn get_id(&self) -> i64 {
        self.id
    }

    pub fn get_username(&self) -> &str {
        &self.username
    }

    pub fn is_admin(&self) -> bool {
        self.is_admin
    }
}
