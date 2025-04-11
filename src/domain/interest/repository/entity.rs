use serde::{Deserialize, Serialize};

use crate::domain::interest::dto::response::{Interest, InterestResponse};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct InterestResult {
    category_id: i32,
    category_name: String,
    interests: Vec<Interest>,
}

impl InterestResult {
    pub fn new(category_id: i32, category_name: String, interests: Vec<Interest>) -> Self {
        Self {
            category_id,
            category_name,
            interests,
        }
    }
    pub fn get_category_id(&self) -> i32 {
        self.category_id
    }

    pub fn get_category_name(&self) -> &str {
        &self.category_name
    }

    pub fn to_response(&self) -> InterestResponse {
        InterestResponse::new(
            self.category_id,
            self.category_name.to_string(),
            self.interests.to_owned(),
        )
    }
}
