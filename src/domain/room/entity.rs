use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct SelsoQuiz {
    id: Option<i64>,
    room_id: i32,
    user_id: i64,
    answer: String,
    is_open: Option<bool>,
}

impl SelsoQuiz {
    pub fn new(room_id: i32, user_id: i64, answer: String) -> Self {
        Self {
            id: None,
            room_id,
            user_id,
            answer,
            is_open: None,
        }
    }

    pub fn get_room_id(&self) -> i32 {
        self.room_id
    }
    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
    pub fn get_answer(&self) -> &str {
        &self.answer
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct SelsoVote {
    id: Option<i64>,
    quiz_id: i64,
    user_id: i64,
    answer: i32,
}

impl SelsoVote {
    pub fn new(quiz_id: i64, user_id: i64, answer: i32) -> Self {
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
    pub fn get_answer(&self) -> i32 {
        self.answer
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
