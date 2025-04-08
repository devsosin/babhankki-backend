use std::str::FromStr;

use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;

use crate::{
    domain::matching::entity::{Matching, MatchingQueue},
    global::errors::CustomError,
};

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct MatchingResponse {
    id: Option<i64>,
    status: MatchingStatus,
    target_dt: Option<NaiveDate>,
}

impl MatchingResponse {
    pub fn from_queue(queue: &MatchingQueue) -> Self {
        Self {
            id: queue.get_id(),
            status: MatchingStatus::from_str("queue").unwrap(),
            target_dt: Some(*queue.get_target_dt()),
        }
    }

    pub fn from_matching(matching: &Matching) -> Self {
        Self {
            id: Some(matching.get_id() as i64),
            status: MatchingStatus::from_str(matching.get_status()).unwrap(),
            target_dt: Some(*matching.get_target_dt()),
        }
    }

    pub fn get_target_dt(&self) -> NaiveDate {
        self.target_dt.unwrap()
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
    pub fn from_queue(queue: MatchingQueue) -> Self {
        Self {
            id: queue.get_id(),
            status: MatchingStatus::from_str("queue").unwrap(),
            target_dt: Some(*queue.get_target_dt()),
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

#[derive(Debug, Serialize, PartialEq, Clone)]
pub enum MatchingStatus {
    // 매칭 없음
    NONE,
    // 매칭 대기 중
    QUEUE,
    // 식당 공개 전
    WAIT,
    // 식당 공개
    PREOPEN,
    // 사전 채팅방 생성
    OPEN,
    // 진행 중 (사실 여기서 끝날때까지 진행중은 없을듯)
    FINISH,
}

impl FromStr for MatchingStatus {
    type Err = CustomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "queue" => Ok(MatchingStatus::QUEUE),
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
