use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::review::entity::Review;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewReview {
    #[validate(length(min = 2))]
    feedback: String,

    #[validate(range(min = 1, max = 5))]
    rating: i32,

    is_good_restaurant: bool,
    restaurant_prefer_ids: Vec<i32>,
    restaurant_feedback: String,

    #[validate(range(min = 1))]
    prefer_id: Option<i64>,
    reason: String,
}

impl NewReview {
    pub fn to_entity(&self, user_id: i64, matching_id: i32) -> Review {
        Review::new(
            user_id,
            matching_id,
            self.rating,
            self.is_good_restaurant,
            self.restaurant_prefer_ids.clone(),
            self.restaurant_feedback.to_string(),
            self.prefer_id,
            self.reason.to_string(),
            self.feedback.to_string(),
        )
    }

    pub fn get_feedback(&self) -> &str {
        &self.feedback
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone, Validate)]
pub struct SearchParam {
    #[validate(range(min = 1))]
    page: Option<i32>,
    #[validate(range(min = 1, max = 100))]
    size: Option<i32>,
}

impl SearchParam {
    pub fn get_page(&self) -> i32 {
        if let Some(page) = self.page {
            return page;
        }

        1
    }
    pub fn get_size(&self) -> i32 {
        if let Some(size) = self.size {
            return size;
        }

        20
    }
}
