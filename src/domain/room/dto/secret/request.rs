use serde::{Deserialize, Serialize};

use crate::domain::room::entity::SecretHeart;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewSecretHeart {
    target_id: i64,
    appeal: String,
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
