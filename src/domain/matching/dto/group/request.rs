use serde::{Deserialize, Serialize};

use crate::domain::matching::entity::MatchingGroup;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewMatchingGroup {
    user_id: i64,
}

impl NewMatchingGroup {
    pub fn new(user_id: i64) -> Self {
        Self { user_id }
    }

    pub fn to_entity(&self, matching_id: i32) -> MatchingGroup {
        MatchingGroup::new(self.user_id, matching_id)
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
}
