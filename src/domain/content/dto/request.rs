use serde::{Deserialize, Serialize};

use crate::domain::content::entity::Content;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewContent {
    question: String,
}

impl NewContent {
    pub fn new(question: String) -> Self {
        Self { question }
    }

    pub fn to_entity(&self) -> Content {
        Content::new(self.question.clone(), true)
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }
}
