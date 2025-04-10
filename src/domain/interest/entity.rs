use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct UserInterest {
    id: Option<i64>,
    user_id: i64,
    interest_id: i32,
}

impl UserInterest {
    pub fn new(user_id: i64, interest_id: i32) -> Self {
        Self {
            id: None,
            user_id,
            interest_id,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Interest {
    id: Option<i32>,
    interest: String,
    is_active: Option<bool>,
    created_at: Option<NaiveDateTime>,
    category_id: i32,
}

impl Interest {
    pub fn new(interest: String, category_id: i32) -> Self {
        Self {
            id: None,
            interest,
            category_id,
            is_active: None,
            created_at: None,
        }
    }

    pub fn get_interest(&self) -> &str {
        &self.interest
    }

    pub fn get_category_id(&self) -> i32 {
        self.category_id
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Category {
    id: Option<i32>,
    category: String,
}

impl Category {
    pub fn new(category: String) -> Self {
        Self { id: None, category }
    }

    pub fn get_category(&self) -> &str {
        &self.category
    }
}
