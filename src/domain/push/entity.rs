use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, Clone, PartialEq)]
pub struct PushToken {
    id: Option<i64>,
    user_id: i64,
    device_key: String,
    token: String,
}

impl PushToken {
    pub fn new(user_id: i64, device_key: String, token: String) -> Self {
        Self {
            id: None,
            user_id: user_id,
            device_key,
            token,
        }
    }

    pub fn id(mut self, id: i64) -> Self {
        self.id = Some(id);
        self
    }

    pub fn get_id(&self) -> i64 {
        self.id.unwrap()
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_device_key(&self) -> &str {
        &self.device_key
    }

    pub fn get_token(&self) -> &str {
        &self.token
    }
}
