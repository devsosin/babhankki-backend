use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{
    dto::{answer::request::NewReviewAnswer, request::NewReview},
    entity::{Review, ReviewAnswer},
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
    async fn create_answer(&self, new_answer: &NewReviewAnswer) -> Result<i32, Arc<CustomError>>;

    async fn read_answers(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<ReviewAnswer>, Arc<CustomError>>;
    async fn delete_answer(&self, answer_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_answer(&self, answer_id: i32) -> Result<(), Arc<CustomError>>;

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
    async fn read_review(&self, user_id: i64, review_id: i64) -> Result<Review, Arc<CustomError>>;
}

impl<T> ReviewUsecase for ReviewUsecaseImpl<T>
where
    T: ReviewRepository,
{
    async fn create_answer(&self, new_answer: &NewReviewAnswer) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_review_answer(new_answer.to_entity())
            .await
    }

    async fn read_answers(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<ReviewAnswer>, Arc<CustomError>> {
        self.repository.get_review_answers(is_active).await
    }
    async fn delete_answer(&self, answer_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_review_answer(answer_id).await
    }
    async fn update_answer(&self, answer_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_review_answer(answer_id).await
    }

    async fn create_review(
        &self,
        user_id: i64,
        matching_id: i32,
        new_review: &NewReview,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_review(new_review.to_entity(user_id, matching_id))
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

    async fn read_review(&self, user_id: i64, review_id: i64) -> Result<Review, Arc<CustomError>> {
        self.repository.get_review(user_id, review_id).await
    }
}
