use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct RoomResponse {
    numbers: HashMap<i64, i32>,
    contents: Vec<Content>,
}

impl RoomResponse {
    pub fn new(numbers: HashMap<i64, i32>, contents: Vec<Content>) -> Self {
        Self { numbers, contents }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct Content {
    id: i32,
    content_type: String,
    question: String,
}
