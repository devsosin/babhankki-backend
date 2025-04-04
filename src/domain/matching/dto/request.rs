use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::domain::matching::entity::MatchingQueue;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewMatchingQueue {
    target_dt: NaiveDate,
}

impl NewMatchingQueue {
    pub fn new(target_dt: NaiveDate) -> Self {
        Self { target_dt }
    }

    pub fn to_entity(&self, user_id: i64) -> MatchingQueue {
        MatchingQueue::new(user_id, self.target_dt)
    }

    pub fn get_target_dt(&self) -> &NaiveDate {
        &self.target_dt
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct QueueSearchParam {
    target_dt: NaiveDate,
}

impl QueueSearchParam {
    pub fn new(target_dt: NaiveDate) -> Self {
        Self { target_dt }
    }

    pub fn get_target_dt(&self) -> &NaiveDate {
        &self.target_dt
    }
}
