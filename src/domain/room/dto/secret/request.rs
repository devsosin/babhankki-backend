use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::room::entity::SecretHeart;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewSecretHeart {
    #[validate(range(min = 1))]
    target_id: i64,
    #[validate(length(min = 1))]
    appeal: String,
    #[validate(length(min = 1))]
    reason: String,
}

impl NewSecretHeart {
    pub fn to_entity(&self, secret_id: i64, user_id: i64) -> SecretHeart {
        SecretHeart::new(
            secret_id,
            user_id,
            self.target_id,
            self.appeal.clone(),
            self.reason.clone(),
        )
    }

    pub fn get_target_id(&self) -> i64 {
        self.target_id
    }
}
