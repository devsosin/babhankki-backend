use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

use crate::domain::matching::dto::{
    group::response::GroupMemberResponse,
    response::{ChatRoom, Restaurant},
};

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct MatchingResult {
    id: i32,
    status: String,
    target_dt: NaiveDate,
    rst_id: Option<i32>,
    rst_name: Option<String>,
    rst_map_key: Option<String>,
    rst_image_key: Option<String>,
    rst_city: Option<String>,
    rst_region: Option<String>,
    chat_id: Option<i32>,
    chat_created_at: Option<NaiveDateTime>,
}

impl MatchingResult {
    pub fn get_id(&self) -> i32 {
        self.id
    }

    pub fn get_status(&self) -> &str {
        &self.status
    }

    pub fn get_target_dt(&self) -> NaiveDate {
        self.target_dt
    }

    pub fn get_restaurant(&self) -> Option<Restaurant> {
        if let Some(rst_id) = self.rst_id {
            return Some(Restaurant::new(
                rst_id,
                self.rst_name.as_ref().unwrap().to_string(),
                self.rst_map_key.as_ref().unwrap().to_string(),
                self.rst_image_key.as_ref().unwrap().to_string(),
                self.rst_city.as_ref().unwrap().to_string(),
                self.rst_region.as_ref().unwrap().to_string(),
            ));
        };
        None
    }

    pub fn get_chatroom(&self) -> Option<ChatRoom> {
        if let Some(chat_id) = self.chat_id {
            return Some(ChatRoom::new(chat_id, self.chat_created_at.unwrap()));
        }

        None
    }
}

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct GroupResult {
    user_id: i64,
    nickname: String,
    image_key: String,
}

impl GroupResult {
    pub fn to_response(&self) -> GroupMemberResponse {
        GroupMemberResponse::new(
            self.user_id,
            self.nickname.to_string(),
            self.image_key.to_string(),
        )
    }
}
