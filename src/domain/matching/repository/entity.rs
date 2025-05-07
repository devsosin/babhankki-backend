use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};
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
