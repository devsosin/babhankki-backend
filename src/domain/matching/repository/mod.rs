use chrono::NaiveDate;
use get_by_id::get_matching;
use get_list::get_matchings;
use queue::{delete::delete_queue, get_list::get_queues, save::save_queue};
use save::save_matching;
use sqlx::PgPool;
use std::sync::Arc;

use crate::global::errors::CustomError;

use super::entity::{Matching, MatchingQueue};

mod queue {
    pub mod delete;
    pub mod get_list;
    pub mod save;
}

mod get_by_id;
mod get_list;
mod save;

pub struct MatchingRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait MatchingRepository: Send + Sync {
    async fn save_matching_queue(&self, queue: MatchingQueue) -> Result<i32, Arc<CustomError>>;
    async fn delete_matching_queue(
        &self,
        user_id: i64,
        queue_id: i32,
    ) -> Result<(), Arc<CustomError>>;

    // 유저 정보도 가져와야함
    async fn get_matching_queues(
        &self,
        target_dt: NaiveDate,
    ) -> Result<Vec<MatchingQueue>, Arc<CustomError>>;

    async fn save_matching(&self, matching: Matching) -> Result<i32, Arc<CustomError>>;
    async fn get_matchings(
        &self,
        user_id: i64,
        month: i32,
    ) -> Result<Vec<Matching>, Arc<CustomError>>;
    async fn get_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<Matching, Arc<CustomError>>;
}

impl MatchingRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl MatchingRepository for MatchingRepoImpl {
    async fn save_matching_queue(&self, queue: MatchingQueue) -> Result<i32, Arc<CustomError>> {
        save_queue(&self.pool, queue).await
    }

    async fn delete_matching_queue(
        &self,
        user_id: i64,
        queue_id: i32,
    ) -> Result<(), Arc<CustomError>> {
        delete_queue(&self.pool, user_id, queue_id).await
    }

    async fn get_matching_queues(
        &self,
        target_dt: NaiveDate,
    ) -> Result<Vec<MatchingQueue>, Arc<CustomError>> {
        get_queues(&self.pool, target_dt).await
    }

    async fn save_matching(&self, matching: Matching) -> Result<i32, Arc<CustomError>> {
        save_matching(&self.pool, matching).await
    }

    async fn get_matchings(
        &self,
        user_id: i64,
        month: i32,
    ) -> Result<Vec<Matching>, Arc<CustomError>> {
        get_matchings(&self.pool, user_id, month).await
    }

    async fn get_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<Matching, Arc<CustomError>> {
        get_matching(&self.pool, user_id, matching_id).await
    }
}
