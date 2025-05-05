use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::review::entity::ReviewAnswer;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewReviewAnswer {
    is_good: bool,
    #[validate(length(min = 2))]
    answer: String,
}

impl NewReviewAnswer {
    pub fn to_entity(&self) -> ReviewAnswer {
        ReviewAnswer::new(self.is_good, self.answer.to_string())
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
