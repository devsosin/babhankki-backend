use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Report {
    id: Option<i64>,
    user_id: i64,
    matching_id: i32,
    reported_id: i64,
    reason: String,
    created_at: Option<NaiveDateTime>,
}

impl Report {
    pub fn new(user_id: i64, matching_id: i32, reported_id: i64, reason: String) -> Self {
        Self {
            id: None,
            user_id,
            matching_id,
            reported_id,
            reason,
            created_at: None,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_matching_id(&self) -> i32 {
        self.matching_id
    }

    pub fn get_reported_id(&self) -> i64 {
        self.reported_id
    }

    pub fn get_reason(&self) -> &str {
        &self.reason
    }
}
