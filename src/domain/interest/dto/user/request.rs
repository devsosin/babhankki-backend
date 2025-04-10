use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewUserInterests {
    interest_ids: Vec<i32>,
}

impl NewUserInterests {
    pub fn new(interest_ids: Vec<i32>) -> Self {
        Self { interest_ids }
    }

    pub fn get_interest_ids(&self) -> &Vec<i32> {
        &self.interest_ids
    }
}
