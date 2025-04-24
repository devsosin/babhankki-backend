use serde::{Deserialize, Serialize};

use crate::domain::content::entity::Content;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewContent {
    content_type: String,
    question: String,
}

impl NewContent {
    pub fn new(content_type: String, question: String) -> Self {
        Self {
            content_type,
            question,
        }
    }

    pub fn to_entity(&self) -> Content {
        Content::new(self.question.clone(), self.content_type.clone())
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }
}
