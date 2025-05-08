use std::collections::HashMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Row, postgres::PgRow};

use crate::domain::matching::dto::{
    group::response::GroupMemberResponse,
    response::{MatchingResponse, MatchingReview, Restaurant, Room},
};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct MatchingResult {
    id: i32,
    status: String,
    target_dt: NaiveDate,
    restaurant: Restaurant,
    is_participated: bool,
    participants: Vec<Participant>,
}

impl MatchingResult {
    pub fn new(
        id: i32,
        status: String,
        target_dt: NaiveDate,
        restaurant: Restaurant,
        is_participated: bool,
        participants: Vec<Participant>,
    ) -> Self {
        Self {
            id,
            status,
            target_dt,
            restaurant,
            is_participated,
            participants,
        }
    }

    pub fn to_response(&self) -> MatchingResponse {
        // 관심사 카운팅
        let mut counter: HashMap<String, u32> = HashMap::new();
        for participant in &self.participants {
            for interest in &participant.interests {
                if counter.contains_key(interest) {
                    let value = counter.get_mut(interest).unwrap();
                    *value += 1;
                } else {
                    counter.insert(interest.to_string(), 1);
                }
            }
        }

        let interests: Vec<String> = counter
            .iter()
            .filter(|(_, v)| **v >= 3)
            .map(|(k, _)| k.to_owned())
            .collect();

        MatchingResponse::from_matching(
            self.id as i64,
            &self.status,
            self.target_dt,
            self.is_participated,
            self.restaurant.clone(),
            interests,
            self.participants.iter().map(|p| p.gender).collect(),
        )
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct Participant {
    gender: bool,
    #[serde(default)]
    interests: Vec<String>,
}

impl<'r> sqlx::FromRow<'r, PgRow> for MatchingResult {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        let id: i32 = row.try_get("id")?;
        let status: String = row.try_get("status")?;
        let target_dt: NaiveDate = row.try_get("target_dt")?;
        let is_participated: bool = row.try_get("is_participated")?;

        let restaurant_json: Value = row.try_get("restaurant")?;
        let restaurant: Restaurant = serde_json::from_value(restaurant_json)
            .map_err(|e| sqlx::Error::Decode(Box::new(e)))?;
        let participants_json: Value = row.try_get("participants")?;
        let participants: Vec<Participant> = serde_json::from_value(participants_json)
            .map_err(|e| sqlx::Error::Decode(Box::new(e)))?;

        Ok(Self::new(
            id,
            status,
            target_dt,
            restaurant,
            is_participated,
            participants,
        ))
    }
}

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct NearMatchingResult {
    id: i32,
    status: String,
    target_dt: NaiveDate,

    restaurant: Value,
    room: Option<Value>,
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

    pub fn get_restaurant(&self) -> Restaurant {
        serde_json::from_value(self.restaurant.clone()).unwrap()
    }

    pub fn get_room(&self) -> Option<Room> {
        if let Some(room) = &self.room {
            return Some(serde_json::from_value(room.clone()).unwrap());
        }

        None
    }
}

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct MatchingDetailResult {
    id: i32,
    status: String,
    target_dt: NaiveDate,

    restaurant: Value,
    review: Option<Value>,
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

    pub fn get_restaurant(&self) -> Restaurant {
        serde_json::from_value(self.restaurant.clone()).unwrap()
    }

    pub fn get_review(&self) -> Option<MatchingReview> {
        if let Some(review) = &self.review {
            return Some(serde_json::from_value(review.clone()).unwrap());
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
