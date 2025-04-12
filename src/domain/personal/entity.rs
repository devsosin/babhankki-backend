use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct PersonalitiesTest {
    id: Option<i64>,
    user_id: i64,
    created_at: Option<NaiveDateTime>,
}

impl PersonalitiesTest {
    pub fn new(user_id: i64) -> Self {
        Self {
            id: None,
            user_id,
            created_at: None,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct PersonalQuestion {
    id: Option<i32>,
    question: String,
    is_active: Option<bool>,
    created_at: Option<NaiveDateTime>,
}

impl PersonalQuestion {
    pub fn new(question: String) -> Self {
        Self {
            id: None,
            question,
            is_active: None,
            created_at: None,
        }
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct PersonalAnswer {
    id: Option<i64>,
    test_id: Option<i64>,
    question_id: i32,
    answer: i32,
}

impl PersonalAnswer {
    pub fn new(question_id: i32, answer: i32) -> Self {
        Self {
            id: None,
            test_id: None,
            question_id,
            answer,
        }
    }

    pub fn get_test_id(&self) -> Option<i64> {
        self.test_id
    }

    pub fn get_question_id(&self) -> i32 {
        self.question_id
    }

    pub fn get_answer(&self) -> i32 {
        self.answer
    }
}
