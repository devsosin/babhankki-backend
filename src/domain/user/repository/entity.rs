use serde::{Deserialize, Serialize};

use crate::domain::user::entity::User;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct UserResult {
    id: i64,
    login_type: String,
    username: String,
    password: String,

    email: String,
    phone: Option<String>,

    is_admin: bool,

    has_profile: bool,
}

impl UserResult {
    pub fn to_user(&self) -> User {
        User::new(
            self.username.to_string(),
            self.password.to_string(),
            self.email.to_string(),
            self.phone.to_owned(),
            None,
            None,
            None,
            self.login_type.to_string(),
        )
        .id(self.id)
        .is_admin(self.is_admin)
        .build()
    }

    pub fn get_has_profile(&self) -> bool {
        self.has_profile
    }
}
