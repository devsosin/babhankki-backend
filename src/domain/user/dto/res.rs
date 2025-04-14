use serde::{Deserialize, Serialize};

use crate::domain::auth::constants::login::LoginType;

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct UserInfo {
    id: i64,
    login_type: LoginType,
    username: String,
    email: String,         // masking
    phone: Option<String>, // masking
    is_admin: bool,
    is_signup: bool,
}

impl UserInfo {
    pub fn new(
        id: i64,
        username: String,
        email: String, // masking
        login_type: LoginType,
        phone: Option<String>, // masking
        is_admin: bool,
        is_signup: bool,
    ) -> Self {
        Self {
            id,
            username,
            email,
            login_type,
            phone,
            is_admin,
            is_signup,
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

    pub fn is_signup(&self) -> bool {
        self.is_signup
    }
}
