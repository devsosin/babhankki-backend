use std::collections::HashMap;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Row, postgres::PgRow};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Room {
    id: Option<i32>,
    matching_id: i32,
    numbers: String,
    contents: String,
    created_at: Option<NaiveDateTime>,
}

impl Room {
    pub fn new(matching_id: i32, numbers: String, contents: String) -> Self {
        Self {
            id: None,
            matching_id,
            numbers,
            contents,
            created_at: None,
        }
    }

    pub fn get_matching_id(&self) -> i32 {
        self.matching_id
    }
    pub fn get_numbers(&self) -> &str {
        &self.numbers
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct SelsoQuiz {
    id: Option<i64>,
    room_id: i32,
    user_id: i64,
    answer: HashMap<String, bool>,
    is_open: Option<bool>,
}

// jsonfield

impl<'r> sqlx::FromRow<'r, PgRow> for SelsoQuiz {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        let id: i64 = row.try_get("id")?;
        let room_id: i32 = row.try_get("room_id")?;
        let user_id: i64 = row.try_get("user_id")?;
        let is_open: bool = row.try_get("is_open")?;
        let answer_json: Value = row.try_get("answer")?;

        let answer: HashMap<String, bool> =
            serde_json::from_value(answer_json).map_err(|e| sqlx::Error::Decode(Box::new(e)))?;

        Ok(Self::new(room_id, user_id, answer)
            .id(id)
            .is_open(is_open)
            .build())
    }
}

impl SelsoQuiz {
    pub fn new(room_id: i32, user_id: i64, answer: HashMap<String, bool>) -> Self {
        Self {
            id: None,
            room_id,
            user_id,
            answer,
            is_open: None,
        }
    }

    pub fn id(&mut self, id: i64) -> &mut Self {
        self.id = Some(id);
        self
    }

    pub fn is_open(&mut self, is_open: bool) -> &mut Self {
        self.is_open = Some(is_open);
        self
    }

    pub fn build(&self) -> Self {
        Self {
            id: self.id,
            room_id: self.room_id,
            user_id: self.user_id,
            answer: self.answer.clone(),
            is_open: self.is_open,
        }
    }

    pub fn get_room_id(&self) -> i32 {
        self.room_id
    }
    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
    pub fn get_answer(&self) -> &HashMap<String, bool> {
        &self.answer
    }

    pub fn get_is_open(&self) -> &Option<bool> {
        &self.is_open
    }

    pub fn set_answer_secret(&mut self) {
        for (_, value) in self.answer.iter_mut() {
            *value = true;
        }
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct SelsoVote {
    id: Option<i64>,
    quiz_id: i64,
    user_id: i64,
    answer: String,
}

impl SelsoVote {
    pub fn new(quiz_id: i64, user_id: i64, answer: String) -> Self {
        Self {
            id: None,
            quiz_id,
            user_id,
            answer,
        }
    }

    pub fn get_quiz_id(&self) -> i64 {
        self.quiz_id
    }
    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
    pub fn get_answer(&self) -> &str {
        &self.answer
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Question {
    id: Option<i64>,
    room_id: i32,
    content_id: i32,
}

impl Question {
    pub fn new(room_id: i32, content_id: i32) -> Self {
        Self {
            id: None,
            room_id,
            content_id,
        }
    }

    pub fn get_room_id(&self) -> i32 {
        self.room_id
    }
    pub fn get_content_id(&self) -> i32 {
        self.content_id
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct QuestionVote {
    id: Option<i64>,
    room_id: i32,
    user_id: i64,
    answer: i32,
}

impl QuestionVote {
    pub fn new(room_id: i32, user_id: i64, answer: i32) -> Self {
        Self {
            id: None,
            room_id,
            user_id,
            answer,
        }
    }

    pub fn get_room_id(&self) -> i32 {
        self.room_id
    }
    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
    pub fn get_answer(&self) -> i32 {
        self.answer
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Secret {
    id: Option<i64>,
    room_id: i32,
    content_id: i32,
}

impl Secret {
    pub fn new(room_id: i32, content_id: i32) -> Self {
        Self {
            id: None,
            room_id,
            content_id,
        }
    }

    pub fn get_room_id(&self) -> i32 {
        self.room_id
    }
    pub fn get_content_id(&self) -> i32 {
        self.content_id
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct SecretHeart {
    id: Option<i64>,
    secret_id: i64,
    user_id: i64,
    target_id: i64,
    appeal: String,
    reason: String,
    // is_send: Option<bool>,
}

impl SecretHeart {
    pub fn new(
        secret_id: i64,
        user_id: i64,
        target_id: i64,
        appeal: String,
        reason: String,
    ) -> Self {
        Self {
            id: None,
            secret_id,
            user_id,
            target_id,
            appeal,
            reason,
            // is_send: None,
        }
    }

    pub fn get_secret_id(&self) -> i64 {
        self.secret_id
    }
    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
    pub fn get_target_id(&self) -> i64 {
        self.target_id
    }
    pub fn get_appeal(&self) -> &str {
        &self.appeal
    }
    pub fn get_reason(&self) -> &str {
        &self.reason
    }
}
