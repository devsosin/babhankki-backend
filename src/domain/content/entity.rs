use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::global::errors::CustomError;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Content {
    id: Option<i32>,
    content_type: String,
    question: String,
    is_active: bool,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub enum ContentType {
    SELSO,    // 자기소개
    SECRET,   // 비밀투표
    QUESTION, // 질문
}

impl FromStr for ContentType {
    type Err = CustomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "selso" => {
                return Ok(ContentType::SELSO);
            }
            "secret" => {
                return Ok(ContentType::SECRET);
            }
            "question" => {
                return Ok(ContentType::QUESTION);
            }
            _ => return Err(CustomError::ValidationError("ContentType".to_string())),
        }
    }
}

impl Content {
    pub fn new(question: String, content_type: String) -> Self {
        Self {
            id: None,
            content_type,
            question,
            is_active: true,
        }
    }

    pub fn get_content_type(&self) -> &str {
        &self.content_type
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }
}
