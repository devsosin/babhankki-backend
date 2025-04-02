use serde::{Deserialize, Serialize};

use crate::domain::push::entity::PushToken;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewPushToken {
    device_key: String,
    token: String,
}

impl NewPushToken {
    pub fn new(device_key: String, token: String) -> Self {
        Self { device_key, token }
    }

    pub fn get_device_key(&self) -> &str {
        &self.device_key
    }

    pub fn get_token(&self) -> &str {
        &self.token
    }

    pub fn to_entity(&self, user_id: i64) -> PushToken {
        PushToken::new(user_id, self.device_key.to_string(), self.token.to_string())
    }
}
