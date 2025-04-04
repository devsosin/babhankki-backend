use std::str::FromStr;

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

use crate::global::errors::CustomError;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Matching {
    id: Option<i32>,
    title: String,
    status: String,
    restaurant_id: i32,
    target_dt: NaiveDate,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub enum MatchingStatus {
    WAIT,       // 식당 공개 전
    PREOPEN,    // 식당 공개 (당일)
    OPEN,       // 사전 채팅방 생성
    INPROGRESS, // 진행 중
    FINISH,     // 종료
}

impl FromStr for MatchingStatus {
    type Err = CustomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "wait" => {
                return Ok(MatchingStatus::WAIT);
            }
            "preopen" => {
                return Ok(MatchingStatus::PREOPEN);
            }
            "open" => {
                return Ok(MatchingStatus::OPEN);
            }
            "inprogress" => {
                return Ok(MatchingStatus::INPROGRESS);
            }
            "finish" => {
                return Ok(MatchingStatus::FINISH);
            }
            _ => return Err(CustomError::ValidationError("MatchingStatus".to_string())),
        }
    }
}

impl Matching {
    pub fn new(title: String, restaurant_id: i32, target_dt: NaiveDate) -> Self {
        Self {
            id: None,
            title,
            status: "wait".to_string(),
            restaurant_id,
            target_dt,
        }
    }

    pub fn get_title(&self) -> &str {
        &self.title
    }

    pub fn get_status(&self) -> &str {
        &self.status
    }

    pub fn get_restaurant_id(&self) -> i32 {
        self.restaurant_id
    }

    pub fn get_target_dt(&self) -> &NaiveDate {
        &self.target_dt
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct MatchingGroup {
    id: Option<i32>,
    user_id: i64,
    matching_id: i32,
    participated_at: Option<NaiveDateTime>,
}

impl MatchingGroup {
    pub fn new(user_id: i64, matching_id: i32) -> Self {
        Self {
            id: None,
            user_id,
            matching_id,
            participated_at: None,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_matching_id(&self) -> i32 {
        self.matching_id
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct MatchingQueue {
    id: Option<i32>,
    user_id: i64,
    target_dt: NaiveDate,
}

impl MatchingQueue {
    pub fn new(user_id: i64, target_dt: NaiveDate) -> Self {
        Self {
            id: None,
            user_id,
            target_dt,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_target_dt(&self) -> &NaiveDate {
        &self.target_dt
    }
}
