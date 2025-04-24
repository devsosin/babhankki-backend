use serde::{Deserialize, Serialize};

use crate::domain::report::entity::Report;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewReport {
    matching_id: i32,
    reported_id: i64,
    reason: String,
}

impl NewReport {
    pub fn to_entity(&self, user_id: i64) -> Report {
        Report::new(
            user_id,
            self.matching_id,
            self.reported_id,
            self.reason.to_owned(),
        )
    }

    pub fn get_reported_id(&self) -> i64 {
        self.reported_id
    }
}
