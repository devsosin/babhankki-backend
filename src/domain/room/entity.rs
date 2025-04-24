use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Room {
    id: Option<i32>,
    matching_id: i32,
    numbers: String,
    created_at: Option<NaiveDateTime>,
}

impl Room {
    pub fn new(matching_id: i32, numbers: String) -> Self {
        Self {
            id: None,
            matching_id,
            numbers,
            created_at: None,
        }
    }

    pub fn get_matching_id(&self) -> i32 {
        self.matching_id
    }
    pub fn get_numbers(&self) -> &str {
        &self.numbers
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct RoomContent {
    id: Option<i64>,
    room_id: i32,
    content_id: i32,
}

impl RoomContent {
    pub fn new(room_id: i32, content_id: i32) -> Self {
        Self {
            id: None,
            room_id,
            content_id,
        }
    }

    pub fn get_room_id(&self) -> i32 {
        self.room_id
    }

    pub fn get_content_id(&self) -> i32 {
        self.content_id
    }
}
