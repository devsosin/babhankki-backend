use serde::{Deserialize, Serialize};

use crate::domain::review::entity::ReviewQuestion;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewReviewQuestion {
    question: String,
    answers: String,
}

impl NewReviewQuestion {
    pub fn new(question: String, answers: String) -> Self {
        Self { question, answers }
    }

    pub fn to_entity(&self) -> ReviewQuestion {
        ReviewQuestion::new(self.question.to_string(), self.answers.to_string())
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
