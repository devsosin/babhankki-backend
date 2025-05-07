use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Review {
    id: Option<i64>,
    user_id: i64,
    matching_id: i32,
    rating: i32,

    is_good_restaurant: bool,
    restaurant_prefer_ids: Vec<i32>,
    restaurant_feedback: String,

    prefer_id: Option<i64>,
    reason: String,
    feedback: String,
    created_at: Option<NaiveDateTime>,
}

impl Review {
    pub fn new(
        user_id: i64,
        matching_id: i32,
        rating: i32,
        is_good_restaurant: bool,
        restaurant_prefer_ids: Vec<i32>,
        restaurant_feedback: String,
        prefer_id: Option<i64>,
        reason: String,
        feedback: String,
    ) -> Self {
        Self {
            id: None,
            user_id,
            matching_id,
            rating,
            is_good_restaurant,
            restaurant_prefer_ids,
            restaurant_feedback,
            prefer_id,
            reason,
            feedback,
            created_at: None,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
    pub fn get_matching_id(&self) -> i32 {
        self.matching_id
    }
    pub fn get_rating(&self) -> i32 {
        self.rating
    }
    pub fn get_is_good_restaurant(&self) -> bool {
        self.is_good_restaurant
    }
    pub fn get_restaurant_prefer_ids(&self) -> &Vec<i32> {
        &self.restaurant_prefer_ids
    }
    pub fn get_restaurant_feedback(&self) -> &str {
        &self.restaurant_feedback
    }
    pub fn get_prefer_id(&self) -> Option<i64> {
        self.prefer_id
    }
    pub fn get_reason(&self) -> &str {
        &self.reason
    }
    pub fn get_feedback(&self) -> &str {
        &self.feedback
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct ReviewAnswer {
    id: Option<i64>,
    is_good: bool,
    answer: String,
    is_active: Option<bool>,
}

impl ReviewAnswer {
    pub fn new(is_good: bool, answer: String) -> Self {
        Self {
            id: None,
            is_good,
            answer,
            is_active: None,
        }
    }
    pub fn is_good(&self) -> bool {
        self.is_good
    }

    pub fn get_answer(&self) -> &str {
        &self.answer
    }
}
