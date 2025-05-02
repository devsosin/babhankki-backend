use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::matching::entity::Matching;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewMatching {
    #[validate(length(min = 5))]
    title: String,
    #[validate(range(min = 1))]
    restaurant_id: i32,
    target_dt: NaiveDate,
}

impl NewMatching {
    pub fn to_entity(&self) -> Matching {
        Matching::new(self.title.to_string(), self.restaurant_id, self.target_dt)
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone, Validate)]
pub struct MatchingSearchParam {
    #[validate(range(min = 2025))]
    year: i32,
    #[validate(range(min = 1, max = 12))]
    month: i32,
}

impl MatchingSearchParam {
    pub fn get_ym(&self) -> String {
        format!("{}-{:02}", self.year, self.month)
    }
}
