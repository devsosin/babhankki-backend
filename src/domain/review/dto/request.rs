use serde::{Deserialize, Serialize};

use crate::domain::review::entity::{Review, ReviewAnswer};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewReview {
    feedback: String,
    prefer_id: Option<i64>,
    answers: Vec<NewReviewAnswer>,
}

impl NewReview {
    pub fn new(prefer_id: Option<i64>, feedback: String, answers: Vec<NewReviewAnswer>) -> Self {
        Self {
            feedback,
            prefer_id,
            answers,
        }
    }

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

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewReviewAnswer {
    question_id: i32,
    answer: String,
}

impl NewReviewAnswer {
    pub fn new(question_id: i32, answer: String) -> Self {
        Self {
            question_id,
            answer,
        }
    }

    pub fn to_entity(&self) -> ReviewAnswer {
        ReviewAnswer::new(self.question_id, self.answer.to_string())
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct SearchParam {
    page: Option<i32>,
    size: Option<i32>,
}

impl SearchParam {
    pub fn is_valid(&self) -> bool {
        if let Some(size) = self.size {
            return 0 < size && size < 100;
        }

        true
    }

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
