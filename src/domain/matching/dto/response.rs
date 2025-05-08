use std::str::FromStr;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::domain::matching::constants::status::MatchingStatus;

// 목록 response
#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct MatchingResponse {
    id: i64,
    status: MatchingStatus,
    target_dt: NaiveDate,
    is_participated: bool,
    restaurant: Restaurant,
    interests: Vec<String>,
    genders: Vec<bool>,
    room_id: Option<i32>,
    review_id: Option<i64>,
}

impl MatchingResponse {
    pub fn from_matching(
        id: i64,
        status: &str,
        target_dt: NaiveDate,
        is_participated: bool,
        restaurant: Restaurant,
        interests: Vec<String>,
        genders: Vec<bool>,
        room_id: Option<i32>,
        review_id: Option<i64>,
    ) -> Self {
        Self {
            id,
            status: MatchingStatus::from_str(status).unwrap(),
            target_dt,
            is_participated,
            restaurant,
            interests,
            genders,
            room_id,
            review_id,
        }
    }
}

// 상세 response
#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct MatchingDetail {
    id: Option<i64>,
    status: MatchingStatus,
    target_dt: Option<NaiveDate>,
    restaurant: Option<Restaurant>,
    room_id: Option<i32>,
    review_id: Option<i64>,
}

impl MatchingDetail {
    pub fn new() -> Self {
        Self {
            id: None,
            status: MatchingStatus::NONE,
            target_dt: None,
            restaurant: None,
            room_id: None,
            review_id: None,
        }
    }

    pub fn from_matching(
        id: i64,
        status: &str,
        target_dt: NaiveDate,
        restaurant: Option<Restaurant>,
        room_id: Option<i32>,
        review_id: Option<i64>,
    ) -> Self {
        // 식당 정보 확인
        Self {
            id: Some(id as i64),
            status: MatchingStatus::from_str(status).unwrap(),
            target_dt: Some(target_dt),
            restaurant,
            room_id,
            review_id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Restaurant {
    id: i32,
    name: String,
    map_key: String,
    image_key: String,
    city: String,
    region: String,
}
