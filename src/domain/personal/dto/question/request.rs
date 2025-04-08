use serde::{Deserialize, Serialize};

use crate::domain::personal::entity::PersonalQuestion;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewPersonalQuestion {
    pq_type: String,
    question: String,
    answers: String,
}

impl NewPersonalQuestion {
    pub fn new(pq_type: String, question: String, answers: String) -> Self {
        Self {
            pq_type,
            question,
            answers,
        }
    }

    pub fn to_entity(&self) -> PersonalQuestion {
        PersonalQuestion::new(
            self.pq_type.to_string(),
            self.question.to_string(),
            self.answers.to_string(),
        )
    }

    pub fn get_pq_type(&self) -> &str {
        &self.pq_type
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct SearchParam {
    is_active: Option<bool>,
}

impl SearchParam {
    pub fn get_is_active(&self) -> Option<bool> {
        self.is_active
    }
}
