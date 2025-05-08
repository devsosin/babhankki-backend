use std::str::FromStr;

use chrono::{NaiveDate, NaiveDateTime};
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
    ) -> Self {
        Self {
            id,
            status: MatchingStatus::from_str(status).unwrap(),
            target_dt,
            is_participated,
            restaurant,
            interests,
            genders,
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
    room: Option<Room>,
    review: Option<MatchingReview>,
}

impl MatchingDetail {
    pub fn new() -> Self {
        Self {
            id: None,
            status: MatchingStatus::NONE,
            target_dt: None,
            restaurant: None,
            room: None,
            review: None,
        }
    }

    pub fn from_matching(
        id: i64,
        status: &str,
        target_dt: NaiveDate,
        restaurant: Option<Restaurant>,
        room: Option<Room>,
        review: Option<MatchingReview>,
    ) -> Self {
        // 식당 정보 확인
        Self {
            id: Some(id as i64),
            status: MatchingStatus::from_str(status).unwrap(),
            target_dt: Some(target_dt),
            restaurant,
            room,
            review,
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

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Room {
    id: i32,
    created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct MatchingReview {
    id: i32,

    // 별점
    rating: i32,

    // 식당 선호여부
    is_good_restaurant: bool,

    prefer_id: i64,
    reason: String,

    feedback: String,
    created_at: NaiveDateTime,
}
