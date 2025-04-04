use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::domain::matching::entity::Matching;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewMatching {
    title: String,
    restaurant_id: i32,
    target_dt: NaiveDate,
}

impl NewMatching {
    pub fn new(title: String, restaurant_id: i32, target_dt: NaiveDate) -> Self {
        Self {
            title,
            target_dt,
            restaurant_id,
        }
    }

    pub fn to_entity(&self) -> Matching {
        Matching::new(self.title.to_string(), self.restaurant_id, self.target_dt)
    }

    pub fn get_target_dt(&self) -> &NaiveDate {
        &self.target_dt
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct MatchingSearchParam {
    month: i32,
}

impl MatchingSearchParam {
    pub fn new(month: i32) -> Self {
        Self { month }
    }

    pub fn get_month(&self) -> i32 {
        self.month
    }
}
