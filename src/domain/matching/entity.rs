use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Matching {
    id: Option<i32>,
    title: String,
    status: String,
    restaurant_id: i32,
    target_dt: NaiveDate,
}

impl Matching {
    pub fn new(title: String, status: String, restaurant_id: i32, target_dt: NaiveDate) -> Self {
        Self {
            id: None,
            title,
            status,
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
