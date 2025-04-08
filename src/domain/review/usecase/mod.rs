use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{
    dto::{question::request::NewReviewQuestion, request::NewReview},
    entity::{Review, ReviewQuestion},
    repository::ReviewRepository,
};

pub struct ReviewUsecaseImpl<T>
where
    T: ReviewRepository,
{
    repository: T,
}

impl<T> ReviewUsecaseImpl<T>
where
    T: ReviewRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait ReviewUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_question(
        &self,
        new_question: &NewReviewQuestion,
    ) -> Result<i32, Arc<CustomError>>;

    async fn read_questions(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<ReviewQuestion>, Arc<CustomError>>;
    async fn delete_question(&self, question_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_question(&self, question_id: i32) -> Result<(), Arc<CustomError>>;

    async fn create_review(
        &self,
        user_id: i64,
        matching_id: i32,
        new_review: &NewReview,
    ) -> Result<i64, Arc<CustomError>>;
    async fn read_reviews(
        &self,
        user_id: i64,
        page: i32,
        size: i32,
    ) -> Result<Vec<Review>, Arc<CustomError>>;
}

impl<T> ReviewUsecase for ReviewUsecaseImpl<T>
where
    T: ReviewRepository,
{
    async fn create_question(
        &self,
        new_question: &NewReviewQuestion,
    ) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_review_question(new_question.to_entity())
            .await
    }

    async fn read_questions(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<ReviewQuestion>, Arc<CustomError>> {
        self.repository.get_review_questions(is_active).await
    }

    async fn delete_question(&self, question_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_review_question(question_id).await
    }

    async fn update_question(&self, question_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_review_question(question_id).await
    }

    async fn create_review(
        &self,
        user_id: i64,
        matching_id: i32,
        new_review: &NewReview,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_review(
                new_review.to_review_entity(user_id, matching_id),
                new_review.to_answer_entities(),
            )
            .await
    }

    async fn read_reviews(
        &self,
        user_id: i64,
        page: i32,
        size: i32,
    ) -> Result<Vec<Review>, Arc<CustomError>> {
        self.repository.get_reviews(user_id, page, size).await
    }
}
