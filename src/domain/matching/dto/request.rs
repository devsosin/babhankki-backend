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
    // 연도 + 월
    year: i32,
    month: i32,
}

impl MatchingSearchParam {
    pub fn new(year: i32, month: i32) -> Self {
        Self { year, month }
    }

    pub fn get_month(&self) -> i32 {
        self.month
    }

    pub fn is_validate(&self) -> bool {
        // 2024 ~ 2099
        self.month >= 1 && self.month <= 12 && self.year >= 2025 && self.year <= 2099
    }

    pub fn get_ym(&self) -> String {
        format!("{}-{:02}", self.year, self.month)
    }
}
