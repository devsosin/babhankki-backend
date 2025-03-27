use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Content {
    id: Option<i32>,
    question: String,
    is_active: bool,
}

impl Content {
    pub fn new(question: String, is_active: bool) -> Self {
        Self {
            id: None,
            question,
            is_active,
        }
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }
}
