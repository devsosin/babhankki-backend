use std::str::FromStr;

use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;

use crate::global::errors::CustomError;

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct MatchingResponse {
    id: i64,
    status: MatchingStatus,
    target_dt: NaiveDate,
    is_participated: bool,
    restaurant: Restaurant,
    participants: Vec<String>,
}

impl MatchingResponse {
    pub fn from_matching(
        id: i64,
        status: &str,
        target_dt: NaiveDate,
        is_participated: bool,
        restaurant: Restaurant,
        participants: Vec<String>,
    ) -> Self {
        Self {
            id,
            status: MatchingStatus::from_str(status).unwrap(),
            target_dt,
            is_participated,
            restaurant,
            participants,
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct MatchingDetail {
    id: Option<i64>,
    status: MatchingStatus,
    target_dt: Option<NaiveDate>,
    restaurant: Option<Restaurant>,
    chatroom: Option<ChatRoom>,
    review: Option<MatchingReview>,
}

impl MatchingDetail {
    pub fn new() -> Self {
        Self {
            id: None,
            status: MatchingStatus::NONE,
            target_dt: None,
            restaurant: None,
            chatroom: None,
            review: None,
        }
    }

    pub fn from_matching(
        id: i64,
        status: &str,
        target_dt: NaiveDate,
        restaurant: Option<Restaurant>,
        chatroom: Option<ChatRoom>,
        review: Option<MatchingReview>,
    ) -> Self {
        // 식당 정보 확인
        Self {
            id: Some(id as i64),
            status: MatchingStatus::from_str(status).unwrap(),
            target_dt: Some(target_dt),
            restaurant,
            chatroom,
            review,
        }
    }
}

// status 다시 정의
#[derive(Debug, Serialize, PartialEq, Clone)]
pub enum MatchingStatus {
    // 확정 전
    WAIT,
    // 매칭 없음
    NONE,
    // 사전 채팅방 생성
    PREOPEN,
    // 진행 중
    OPEN,
    // 진행 중 (사실 여기서 끝날때까지 진행중은 없을듯)
    FINISH,
}

impl FromStr for MatchingStatus {
    type Err = CustomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "wait" => Ok(MatchingStatus::WAIT),
            "preopen" => Ok(MatchingStatus::PREOPEN),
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

#[derive(Debug, Serialize, PartialEq, Clone)]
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
pub struct ChatRoom {
    id: i32,
    created_at: NaiveDateTime,
}

impl ChatRoom {
    pub fn new(id: i32, created_at: NaiveDateTime) -> Self {
        Self { id, created_at }
    }
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct MatchingReview {
    id: i32,
    prefer_nickname: String,
    prefer_image_key: String,
    feedback: String,
    created_at: NaiveDateTime,
}

impl MatchingReview {
    pub fn new(
        id: i32,
        prefer_nickname: String,
        prefer_image_key: String,
        feedback: String,
        created_at: NaiveDateTime,
    ) -> Self {
        Self {
            id,
            prefer_nickname,
            prefer_image_key,
            feedback,
            created_at,
        }
    }
}
