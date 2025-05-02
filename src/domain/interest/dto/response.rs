use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct InterestResponse {
    category_id: i32,
    category_name: String,
    interests: Vec<Interest>,
}

impl InterestResponse {
    pub fn new(category_id: i32, category_name: String, interests: Vec<Interest>) -> Self {
        Self {
            category_id,
            category_name,
            interests,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct Interest {
    id: i32,
    name: String,
}
