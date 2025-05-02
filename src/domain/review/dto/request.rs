use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::review::entity::{Review, ReviewAnswer};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewReview {
    #[validate(length(min = 2))]
    feedback: String,

    #[validate(range(min = 1))]
    prefer_id: Option<i64>,

    #[validate(nested)]
    answers: Vec<NewReviewAnswer>,
}

impl NewReview {
    pub fn to_review_entity(&self, user_id: i64, matching_id: i32) -> Review {
        Review::new(
            user_id,
            matching_id,
            self.prefer_id,
            self.feedback.to_string(),
        )
    }

    pub fn to_answer_entities(&self) -> Vec<ReviewAnswer> {
        self.answers.iter().map(|r| r.to_entity()).collect()
    }

    pub fn get_feedback(&self) -> &str {
        &self.feedback
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewReviewAnswer {
    #[validate(range(min = 1))]
    question_id: i32,
    #[validate(length(min = 1))]
    answer: String,
}

impl NewReviewAnswer {
    pub fn to_entity(&self) -> ReviewAnswer {
        ReviewAnswer::new(self.question_id, self.answer.to_string())
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone, Validate)]
pub struct SearchParam {
    #[validate(range(min = 1))]
    page: Option<i32>,
    #[validate(range(min = 1, max = 100))]
    size: Option<i32>,
}

impl SearchParam {
    pub fn get_page(&self) -> i32 {
        if let Some(page) = self.page {
            return page;
        }

        1
    }
    pub fn get_size(&self) -> i32 {
        if let Some(size) = self.size {
            return size;
        }

        20
    }
}
