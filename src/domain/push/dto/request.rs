use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::push::entity::PushToken;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewPushToken {
    #[validate(length(min = 4))]
    device_key: String,
    #[validate(length(min = 4))]
    token: String,
}

impl NewPushToken {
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
