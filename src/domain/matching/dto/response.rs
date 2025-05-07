use std::str::FromStr;

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

use crate::global::errors::CustomError;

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

// status 다시 정의
#[derive(Debug, Serialize, PartialEq, Clone)]
pub enum MatchingStatus {
    NONE,
    WAIT,
    CONFIRM,
    OPEN,
    FINISH,
}

impl FromStr for MatchingStatus {
    type Err = CustomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "wait" => Ok(MatchingStatus::WAIT),
            "confirm" => Ok(MatchingStatus::CONFIRM),
            "open" => Ok(MatchingStatus::OPEN),
            "finish" => Ok(MatchingStatus::FINISH),
            _ => Ok(MatchingStatus::NONE),
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct Review {
    id: Option<i64>,
    // perfer user info
    prefer_id: Option<i64>,
    // 항목도 좃같이 많이 넣어놨던데.. 하..
    feedback: String,
    // stickers.. (questions)
    created_at: Option<NaiveDateTime>,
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

impl Restaurant {
    pub fn new(
        id: i32,
        name: String,
        map_key: String,
        image_key: String,
        city: String,
        region: String,
    ) -> Self {
        Self {
            id,
            name,
            map_key,
            image_key,
            city,
            region,
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct Room {
    id: i32,
    created_at: NaiveDateTime,
}

impl Room {
    pub fn new(id: i32, created_at: NaiveDateTime) -> Self {
        Self { id, created_at }
    }
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct MatchingReview {
    id: i32,

    // 별점
    rating: i32,

    // 식당 선호여부
    is_prefer_restaurant: bool,
    // 메이트 선호여부
    is_prefer_mate: bool,

    feedback: String,
    created_at: NaiveDateTime,
}

impl MatchingReview {
    pub fn new(
        id: i32,
        rating: i32,
        is_prefer_restaurant: bool,
        is_prefer_mate: bool,
        feedback: String,
        created_at: NaiveDateTime,
    ) -> Self {
        Self {
            id,
            rating,
            is_prefer_restaurant,
            is_prefer_mate,
            feedback,
            created_at,
        }
    }
}
