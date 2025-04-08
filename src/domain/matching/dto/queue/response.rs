use chrono::NaiveDate;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct QueueMember {
    id: i64,
    target_dt: NaiveDate,
    user: UserInfo,
    // mbti, 성향, 관심사
}

impl QueueMember {
    pub fn new(id: i64, target_dt: NaiveDate, user: UserInfo) -> Self {
        Self {
            id,
            target_dt,
            user,
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct UserInfo {
    id: i64,
    nickname: String,
    image_key: String,
}

impl UserInfo {
    pub fn new(id: i64, nickname: String, image_key: String) -> Self {
        Self {
            id,
            nickname,
            image_key,
        }
    }
}
