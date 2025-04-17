use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

use crate::domain::matching::dto::{
    group::response::GroupMemberResponse,
    response::{ChatRoom, MatchingReview, Restaurant},
};

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct MatchingResult {
    id: i32,
    status: String,
    target_dt: NaiveDate,

    rst_id: i32,
    rst_name: String,
    rst_map_key: String,
    rst_image_key: String,
    rst_city: String,
    rst_region: String,

    is_participated: bool,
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

    pub fn get_restaurant(&self) -> Restaurant {
        Restaurant::new(
            self.rst_id,
            self.rst_name.to_string(),
            self.rst_map_key.to_string(),
            self.rst_image_key.to_string(),
            self.rst_city.to_string(),
            self.rst_region.to_string(),
        )
    }

    pub fn is_participated(&self) -> bool {
        self.is_participated
    }
}

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct NearMatchingResult {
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

impl NearMatchingResult {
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
pub struct MatchingDetailResult {
    id: i32,
    status: String,
    target_dt: NaiveDate,

    rst_id: Option<i32>,
    rst_name: Option<String>,
    rst_map_key: Option<String>,
    rst_image_key: Option<String>,
    rst_city: Option<String>,
    rst_region: Option<String>,

    review_id: Option<i32>,
    // 닉네임 추적 못하게 하려면 문자열로 넣는게 맞는듯? entity 변경해야되나
    prefer_nickname: Option<String>,
    prefer_image_key: Option<String>,
    feedback: String,
    review_created_at: Option<NaiveDateTime>,
}

impl MatchingDetailResult {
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

    pub fn get_review(&self) -> Option<MatchingReview> {
        if let Some(review_id) = self.review_id {
            return Some(MatchingReview::new(
                review_id,
                self.prefer_nickname.as_ref().unwrap().to_string(),
                self.prefer_image_key.as_ref().unwrap().to_string(),
                self.feedback.to_string(),
                self.review_created_at.unwrap(),
            ));
        }

        None
    }
}

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct GroupResult {
    user_id: i64,
    number: i32,
    nickname: String,
    image_key: String,
}

impl GroupResult {
    pub fn to_response(&self) -> GroupMemberResponse {
        GroupMemberResponse::new(
            self.user_id,
            self.number,
            self.nickname.to_string(),
            self.image_key.to_string(),
        )
    }
}
