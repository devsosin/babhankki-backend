use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::personal::entity::PersonalQuestion;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewPersonalQuestion {
    #[validate(length(min = 4))]
    question: String,
}

impl NewPersonalQuestion {
    pub fn to_entity(&self) -> PersonalQuestion {
        PersonalQuestion::new(self.question.to_string())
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
