use chrono::NaiveDate;
use entity::{GroupResult, MatchingDetailResult, NearMatchingResult, QueueMemberResult};
use get_by_id::get_matching;
use get_list::get_matchings;
use get_near::get_near_matching;
use group::{
    delete::delete_group, get_list::get_group_members, save::save_groups, update::update_group,
};
use queue::{
    delete::delete_queue, get_by_user_id::get_queues_by_user, get_list::get_queues,
    get_near::get_near_queue, save::save_queue,
};
use save::save_matching;
use sqlx::PgPool;
use std::sync::Arc;

use crate::global::errors::CustomError;

use super::entity::{Matching, MatchingGroup, MatchingQueue};

mod queue {
    pub mod delete;
    pub mod get_by_user_id;
    pub mod get_list;
    pub mod get_near;
    pub mod save;
}

mod group {
    pub mod delete;
    pub mod get_list;
    pub mod save;
    pub mod update;
}

mod entity;
mod get_by_id;
mod get_list;
mod get_near;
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
        queue_id: i64,
    ) -> Result<(), Arc<CustomError>>;

    // 유저 정보도 가져와야함
    async fn get_matching_queues(
        &self,
        target_dt: NaiveDate,
    ) -> Result<Vec<QueueMemberResult>, Arc<CustomError>>;
    async fn get_near_queue(&self, user_id: i64) -> Result<MatchingQueue, Arc<CustomError>>;
    async fn get_queues(
        &self,
        user_id: i64,
        month: i32,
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
    ) -> Result<MatchingDetailResult, Arc<CustomError>>;
    async fn get_near_matching(&self, user_id: i64)
    -> Result<NearMatchingResult, Arc<CustomError>>;

    async fn save_groups(&self, groups: Vec<MatchingGroup>) -> Result<Vec<i64>, Arc<CustomError>>;
    async fn delete_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;
    async fn get_group_members(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<Vec<GroupResult>, Arc<CustomError>>;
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
        queue_id: i64,
    ) -> Result<(), Arc<CustomError>> {
        delete_queue(&self.pool, user_id, queue_id).await
    }

    async fn get_matching_queues(
        &self,
        target_dt: NaiveDate,
    ) -> Result<Vec<QueueMemberResult>, Arc<CustomError>> {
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
    ) -> Result<MatchingDetailResult, Arc<CustomError>> {
        get_matching(&self.pool, user_id, matching_id).await
    }

    async fn save_groups(&self, groups: Vec<MatchingGroup>) -> Result<Vec<i64>, Arc<CustomError>> {
        save_groups(&self.pool, groups).await
    }

    async fn delete_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>> {
        delete_group(&self.pool, user_id, matching_id).await
    }

    async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>> {
        update_group(&self.pool, user_id, matching_id).await
    }

    async fn get_group_members(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<Vec<GroupResult>, Arc<CustomError>> {
        get_group_members(&self.pool, user_id, matching_id).await
    }

    async fn get_near_queue(&self, user_id: i64) -> Result<MatchingQueue, Arc<CustomError>> {
        get_near_queue(&self.pool, user_id).await
    }

    async fn get_near_matching(
        &self,
        user_id: i64,
    ) -> Result<NearMatchingResult, Arc<CustomError>> {
        get_near_matching(&self.pool, user_id).await
    }

    async fn get_queues(
        &self,
        user_id: i64,
        month: i32,
    ) -> Result<Vec<MatchingQueue>, Arc<CustomError>> {
        get_queues_by_user(&self.pool, user_id, month).await
    }
}
