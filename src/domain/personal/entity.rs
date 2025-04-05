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
    pq_type: String,
    question: String,
    answers: String,
    is_active: Option<bool>,
    created_at: Option<NaiveDateTime>,
}

pub enum QuestionType {
    MULTIPLE, // 객관식
    ESSAY,    // 주관식
    RATING,   // 라디오
    STAR,     // 별점 평가형
}

impl PersonalQuestion {
    pub fn new(pq_type: String, question: String, answers: String) -> Self {
        Self {
            id: None,
            pq_type,
            question,
            answers,
            is_active: None,
            created_at: None,
        }
    }

    pub fn get_pq_type(&self) -> &str {
        &self.pq_type
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }

    pub fn get_answers(&self) -> &str {
        &self.answers
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct PersonalAnswer {
    id: Option<i64>,
    test_id: Option<i64>,
    question_id: i32,
    answer: String,
}

impl PersonalAnswer {
    pub fn new(question_id: i32, answer: String) -> Self {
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

    pub fn get_answer(&self) -> &str {
        &self.answer
    }
}
