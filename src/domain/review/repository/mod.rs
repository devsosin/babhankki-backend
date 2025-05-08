use sqlx::PgPool;
use std::sync::Arc;

use crate::global::errors::CustomError;

use super::entity::{Review, ReviewAnswer};

use answer::{
    delete::delete_answer, get_list::get_answers, save::save_answer, update::update_answer,
};
use get_by_id::get_review;
use get_list::get_reviews;
use save::save_review;

mod answer {
    pub mod delete;
    pub mod get_list;
    pub mod save;
    pub mod update;
}

mod get_by_id;
mod get_list;
mod save;

pub struct ReviewRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait ReviewRepository: Send + Sync {
    async fn save_review_answer(&self, question: ReviewAnswer) -> Result<i32, Arc<CustomError>>;
    async fn get_review_answers(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<ReviewAnswer>, Arc<CustomError>>;
    async fn update_review_answer(&self, answer_id: i32) -> Result<(), Arc<CustomError>>;
    async fn delete_review_answer(&self, answer_id: i32) -> Result<(), Arc<CustomError>>;

    async fn save_review(&self, review: Review) -> Result<i64, Arc<CustomError>>;
    async fn get_reviews(
        &self,
        user_id: i64,
        page: i32,
        size: i32,
    ) -> Result<Vec<Review>, Arc<CustomError>>;
    async fn get_review(&self, user_id: i64, review_id: i64) -> Result<Review, Arc<CustomError>>;
}

impl ReviewRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl ReviewRepository for ReviewRepoImpl {
    async fn save_review_answer(&self, answer: ReviewAnswer) -> Result<i32, Arc<CustomError>> {
        save_answer(&self.pool, answer).await
    }

    async fn delete_review_answer(&self, answer_id: i32) -> Result<(), Arc<CustomError>> {
        delete_answer(&self.pool, answer_id).await
    }

    async fn get_review_answers(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<ReviewAnswer>, Arc<CustomError>> {
        get_answers(&self.pool, is_active).await
    }

    async fn update_review_answer(&self, answer_id: i32) -> Result<(), Arc<CustomError>> {
        update_answer(&self.pool, answer_id).await
    }

    async fn save_review(&self, review: Review) -> Result<i64, Arc<CustomError>> {
        save_review(&self.pool, review).await
    }

    async fn get_reviews(
        &self,
        user_id: i64,
        page: i32,
        size: i32,
    ) -> Result<Vec<Review>, Arc<CustomError>> {
        get_reviews(&self.pool, user_id, page, size).await
    }

    async fn get_review(&self, user_id: i64, review_id: i64) -> Result<Review, Arc<CustomError>> {
        get_review(&self.pool, user_id, review_id).await
    }
}
