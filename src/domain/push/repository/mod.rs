use std::sync::Arc;

// use delete::delete_banner;
// use get_list::get_banners;
use save::save_push_token;
use sqlx::PgPool;
// use update::update_banner;

use crate::global::errors::CustomError;

use super::entity::PushToken;

mod save;

pub struct PushRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait PushRepository: Send + Sync {
    // 지우고 새로 추가
    async fn save_push_token(&self, push_token: PushToken) -> Result<i64, Arc<CustomError>>;
    // async fn get_push_tokens(&self) -> Result<Vec<PushToken>, Arc<CustomError>>;
    // async fn delete_push_token(&self, user_id: i64) -> Result<(), Arc<CustomError>>;
    // async fn update_push_token(&self, user_id: i64) -> Result<(), Arc<CustomError>>;
}

impl PushRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl PushRepository for PushRepoImpl {
    async fn save_push_token(&self, push_token: PushToken) -> Result<i64, Arc<CustomError>> {
        save_push_token(&self.pool, push_token).await
    }

    // async fn get_push_tokens(&self) -> Result<Vec<PushToken>, Arc<CustomError>> {
    //     get_push_tokens(&self.pool).await
    // }

    // async fn delete_push_token(&self, banner_id: i64) -> Result<(), Arc<CustomError>> {
    //     delete_push_token(&self.pool, banner_id).await
    // }

    // async fn update_push_token(&self, banner_id: i64) -> Result<(), Arc<CustomError>> {
    //     update_push_token(&self.pool, banner_id).await
    // }
}
