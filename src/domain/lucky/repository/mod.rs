use std::sync::Arc;

use allocate::save_today_lucky;
use delete::delete_lucky;
use get_by_user_id::get_today_lucky;
use get_list::get_luckys;
use save::save_lucky;
use sqlx::PgPool;
use update::update_lucky;

use crate::global::errors::CustomError;

use super::entity::Lucky;

mod allocate;
mod delete;
mod get_by_user_id;
mod get_list;
mod save;
mod update;

pub struct LuckyRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait LuckyRepository: Send + Sync {
    async fn save_lucky(&self, lucky: Lucky) -> Result<i32, Arc<CustomError>>;
    async fn get_luckys(&self) -> Result<Vec<Lucky>, Arc<CustomError>>;
    async fn delete_lucky(&self, lucky_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_lucky(&self, lucky_id: i32) -> Result<(), Arc<CustomError>>;
    async fn save_today_lucky(&self) -> Result<Vec<i64>, Arc<CustomError>>;
    async fn get_today_lucky(&self, user_id: i64) -> Result<Lucky, Arc<CustomError>>;
}

impl LuckyRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl LuckyRepository for LuckyRepoImpl {
    async fn save_lucky(&self, lucky: Lucky) -> Result<i32, Arc<CustomError>> {
        save_lucky(&self.pool, lucky).await
    }

    async fn get_luckys(&self) -> Result<Vec<Lucky>, Arc<CustomError>> {
        get_luckys(&self.pool).await
    }

    async fn delete_lucky(&self, lucky_id: i32) -> Result<(), Arc<CustomError>> {
        delete_lucky(&self.pool, lucky_id).await
    }

    async fn update_lucky(&self, lucky_id: i32) -> Result<(), Arc<CustomError>> {
        update_lucky(&self.pool, lucky_id).await
    }

    async fn save_today_lucky(&self) -> Result<Vec<i64>, Arc<CustomError>> {
        save_today_lucky(&self.pool).await
    }

    async fn get_today_lucky(&self, user_id: i64) -> Result<Lucky, Arc<CustomError>> {
        get_today_lucky(&self.pool, user_id).await
    }
}
