use std::collections::HashMap;

use serde::{Deserialize, Serialize};

// nickname, profile image
#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct RoomResponse {
    numbers: HashMap<i64, i32>,
    contents: Vec<String>,
}

impl RoomResponse {
    pub fn new(numbers: HashMap<i64, i32>, contents: Vec<String>) -> Self {
        Self { numbers, contents }
    }
}
