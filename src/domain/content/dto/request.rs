use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::content::entity::Content;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewContent {
    #[validate(length(min = 2))]
    content_type: String,
    #[validate(length(min = 2))]
    question: String,
}

enum ContentType {
    SELSO,
    SECRET,
    QUESTION,
}

impl NewContent {
    pub fn to_entity(&self) -> Content {
        Content::new(self.question.clone(), self.content_type.clone())
    }

    pub fn get_question(&self) -> &str {
        &self.question
    }
}
