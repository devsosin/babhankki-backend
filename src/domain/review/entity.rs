use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Review {
    id: Option<i64>,
    user_id: i64,
    matching_id: i32,
    prefer_id: Option<i64>,
    feedback: String,
    created_at: Option<NaiveDateTime>,
}

impl Review {
    pub fn new(user_id: i64, matching_id: i32, prefer_id: Option<i64>, feedback: String) -> Self {
        Self {
            id: None,
            user_id,
            matching_id,
            prefer_id,
            feedback,
            created_at: None,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_matching_id(&self) -> i32 {
        self.matching_id
    }

    pub fn get_prefer_id(&self) -> Option<i64> {
        self.prefer_id
    }

    pub fn get_feedback(&self) -> &str {
        &self.feedback
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct ReviewQuestion {
    id: Option<i32>,
    question: String,
    answers: String,
    is_active: Option<bool>,
    created_at: Option<NaiveDateTime>,
}

impl ReviewQuestion {
    pub fn new(question: String, answers: String) -> Self {
        Self {
            id: None,
            question,
            answers,
            is_active: None,
            created_at: None,
        }
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }

    pub fn get_answers(&self) -> &str {
        &self.answers
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct ReviewAnswer {
    id: Option<i64>,
    review_id: Option<i64>,
    question_id: i32,
    answer: String,
}

impl ReviewAnswer {
    pub fn new(question_id: i32, answer: String) -> Self {
        Self {
            id: None,
            review_id: None,
            question_id,
            answer,
        }
    }

    pub fn get_review_id(&self) -> Option<i64> {
        self.review_id
    }

    pub fn get_question_id(&self) -> i32 {
        self.question_id
    }

    pub fn get_answer(&self) -> &str {
        &self.answer
    }
}
