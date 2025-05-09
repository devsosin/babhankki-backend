use sqlx::PgPool;
use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{constants::status::MatchingStatus, entity::Matching};
use entity::{MatchingDetailResult, MatchingResult, NearMatchingResult};
use finish::finish_matching;
use get_by_id::get_matching;
use get_list::{get_matchings, get_matchings_with_month};
use get_near::get_near_matching;
use group::{delete::delete_group, save::save_group, update::update_group};
use save::save_matching;
use update::{add_member_in_room, remove_member_in_room, update_matching};

mod group {
    pub mod delete;
    pub mod save;
    pub mod update;
}

mod entity;
mod finish;
mod get_by_id;
mod get_list;
mod get_near;
mod save;
mod update;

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
    async fn finish_matching(&self) -> Result<Vec<i64>, Arc<CustomError>>;

    async fn save_group(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<(i64, Vec<i64>), Arc<CustomError>>;
    async fn delete_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;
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

    async fn save_group(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<(i64, Vec<i64>), Arc<CustomError>> {
        let mut transaction = match self.pool.begin().await {
            Ok(tr) => tr,
            Err(e) => return Err(Arc::new(CustomError::DatabaseError(e.into()))),
        };

        let id = save_group(&mut transaction, user_id, matching_id).await?;

        let mut user_ids = Vec::new();
        if let Ok(ids) =
            update_matching(&mut transaction, matching_id, MatchingStatus::CONFIRM).await
        {
            user_ids = ids;
        }

        // 룸 있으면 번호 추가 부여
        let _ = add_member_in_room(&mut transaction, user_id, matching_id).await;

        transaction.commit().await.map_err(|e| {
            let err_msg = format!("Error(SaveGroup): {:?}", &e);
            tracing::error!("{}", err_msg);
            Arc::new(CustomError::DatabaseError(e.into()))
        })?;

        Ok((id, user_ids))
    }

    async fn delete_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>> {
        let mut transaction = match self.pool.begin().await {
            Ok(tr) => tr,
            Err(e) => return Err(Arc::new(CustomError::DatabaseError(e.into()))),
        };

        delete_group(&self.pool, user_id, matching_id).await?;

        // 5명 아래가 되면 확정 취소
        let _ = update_matching(&mut transaction, matching_id, MatchingStatus::WAIT).await;

        // 룸 있으면 해당 번호 삭제
        let _ = remove_member_in_room(&mut transaction, user_id, matching_id).await;

        transaction.commit().await.map_err(|e| {
            let err_msg = format!("Error(DeleteGroup): {:?}", &e);
            tracing::error!("{}", err_msg);
            Arc::new(CustomError::DatabaseError(e.into()))
        })?;

        Ok(())
    }

    async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>> {
        update_group(&self.pool, user_id, matching_id).await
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

    async fn finish_matching(&self) -> Result<Vec<i64>, Arc<CustomError>> {
        finish_matching(&self.pool).await
    }
}
