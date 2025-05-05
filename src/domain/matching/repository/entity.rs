use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

use crate::domain::matching::dto::{
    group::response::GroupMemberResponse,
    response::{MatchingResponse, MatchingReview, Restaurant, Room},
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
    participants: Vec<String>,
}

impl MatchingResult {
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

    pub fn to_response(&self) -> MatchingResponse {
        MatchingResponse::from_matching(
            self.id as i64,
            &self.status,
            self.target_dt,
            self.is_participated,
            self.get_restaurant(),
            self.participants.to_owned(),
        )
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

    room_id: Option<i32>,
    room_created_at: Option<NaiveDateTime>,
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

    pub fn get_room(&self) -> Option<Room> {
        if let Some(room_id) = self.room_id {
            return Some(Room::new(room_id, self.room_created_at.unwrap()));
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
    rating: i32,
    is_good_restaurant: bool,
    prefer_id: Option<i64>,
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
                self.rating,
                self.is_good_restaurant,
                self.prefer_id.is_some(),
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
