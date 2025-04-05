use sqlx::PgPool;
use std::sync::Arc;

use crate::global::errors::CustomError;

use super::entity::{Review, ReviewAnswer, ReviewQuestion};

use answer::save::save_answers;
use get_list::get_reviews;
use question::{
    delete::delete_question, get_list::get_questions, save::save_question, update::update_question,
};
use save::save_review;

mod question {
    pub mod delete;
    pub mod get_list;
    pub mod save;
    pub mod update;
}

mod answer {
    pub mod save;
}

mod get_list;
mod save;

pub struct ReviewRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait ReviewRepository: Send + Sync {
    async fn save_review_question(&self, question: ReviewQuestion)
    -> Result<i32, Arc<CustomError>>;
    async fn get_review_questions(&self) -> Result<Vec<ReviewQuestion>, Arc<CustomError>>;
    async fn update_review_question(&self, question_id: i32) -> Result<(), Arc<CustomError>>;
    async fn delete_review_question(&self, question_id: i32) -> Result<(), Arc<CustomError>>;

    async fn save_review(
        &self,
        review: Review,
        answers: Vec<ReviewAnswer>,
    ) -> Result<i32, Arc<CustomError>>;
    async fn get_reviews(&self, user_id: i64) -> Result<Vec<Review>, Arc<CustomError>>;

    // async fn get_matching(
    //     &self,
    //     user_id: i64,
    //     matching_id: i32,
    // ) -> Result<Matching, Arc<CustomError>>;

    // async fn delete_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;
    // async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;
    // async fn get_group_members(
    //     &self,
    //     user_id: i64,
    //     matching_id: i32,
    // ) -> Result<Vec<MatchingGroup>, Arc<CustomError>>;
}

impl ReviewRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl ReviewRepository for ReviewRepoImpl {
    async fn save_review_question(
        &self,
        question: ReviewQuestion,
    ) -> Result<i32, Arc<CustomError>> {
        save_question(&self.pool, question).await
    }

    async fn delete_review_question(&self, question_id: i32) -> Result<(), Arc<CustomError>> {
        delete_question(&self.pool, question_id).await
    }

    async fn get_review_questions(&self) -> Result<Vec<ReviewQuestion>, Arc<CustomError>> {
        get_questions(&self.pool).await
    }

    async fn update_review_question(&self, question_id: i32) -> Result<(), Arc<CustomError>> {
        update_question(&self.pool, question_id).await
    }

    async fn save_review(
        &self,
        review: Review,
        answers: Vec<ReviewAnswer>,
    ) -> Result<i32, Arc<CustomError>> {
        let mut transaction = match self.pool.begin().await {
            Ok(tr) => tr,
            Err(e) => return Err(Arc::new(CustomError::DatabaseError(e.into()))),
        };
        let review_id = save_review(&mut transaction, review).await?;
        save_answers(&mut transaction, review_id, answers).await?;
        return Ok(review_id);
    }

    async fn get_reviews(&self, user_id: i64) -> Result<Vec<Review>, Arc<CustomError>> {
        get_reviews(&self.pool, user_id).await
    }
}
