use sqlx::PgPool;
use std::sync::Arc;

use crate::global::errors::CustomError;

use super::entity::{Matching, MatchingGroup};
use entity::{GroupResult, MatchingDetailResult, MatchingResult, NearMatchingResult};
use get_by_id::get_matching;
use get_list::{get_matchings, get_matchings_with_month};
use get_near::get_near_matching;
use group::{
    delete::delete_group, get_list::get_group_members, save::save_group, update::update_group,
};
use save::save_matching;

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
    async fn save_matching(&self, matching: Matching) -> Result<i32, Arc<CustomError>>;
    async fn get_matchings_with_month(
        &self,
        user_id: i64,
        ym: &str,
    ) -> Result<Vec<MatchingResult>, Arc<CustomError>>;
    async fn get_matchings(&self, user_id: i64) -> Result<Vec<MatchingResult>, Arc<CustomError>>;
    async fn get_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<MatchingDetailResult, Arc<CustomError>>;
    async fn get_near_matching(&self, user_id: i64)
    -> Result<NearMatchingResult, Arc<CustomError>>;

    async fn save_group(&self, user_id: i64, matching_id: i32) -> Result<i64, Arc<CustomError>>;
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
    async fn save_matching(&self, matching: Matching) -> Result<i32, Arc<CustomError>> {
        save_matching(&self.pool, matching).await
    }

    async fn get_matchings_with_month(
        &self,
        user_id: i64,
        ym: &str,
    ) -> Result<Vec<MatchingResult>, Arc<CustomError>> {
        get_matchings_with_month(&self.pool, user_id, ym).await
    }

    async fn get_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<MatchingDetailResult, Arc<CustomError>> {
        get_matching(&self.pool, user_id, matching_id).await
    }

    async fn save_group(&self, user_id: i64, matching_id: i32) -> Result<i64, Arc<CustomError>> {
        save_group(&self.pool, user_id, matching_id).await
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

    async fn get_near_matching(
        &self,
        user_id: i64,
    ) -> Result<NearMatchingResult, Arc<CustomError>> {
        get_near_matching(&self.pool, user_id).await
    }

    async fn get_matchings(&self, user_id: i64) -> Result<Vec<MatchingResult>, Arc<CustomError>> {
        get_matchings(&self.pool, user_id).await
    }
}
