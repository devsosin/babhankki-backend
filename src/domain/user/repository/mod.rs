use std::sync::Arc;

use entity::UserResult;
use get_by_id::get_by_id;
use get_by_username::get_by_username;
use save::save_user;
use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::User;

mod entity;
pub mod get_by_id;
pub mod get_by_username;
pub mod save;

pub struct UserRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait UserRepository: Send + Sync {
    async fn save_user(&self, user: User) -> Result<i64, Arc<CustomError>>;
    async fn get_by_id(&self, id: i64) -> Result<User, Arc<CustomError>>;
    async fn get_by_username(&self, username: &str) -> Result<UserResult, Arc<CustomError>>;
}

impl UserRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl UserRepository for UserRepoImpl {
    async fn save_user(&self, user: User) -> Result<i64, Arc<CustomError>> {
        save_user(&self.pool, user).await
    }

    async fn get_by_id(&self, id: i64) -> Result<User, Arc<CustomError>> {
        get_by_id(&self.pool, id).await
    }

    async fn get_by_username(&self, username: &str) -> Result<UserResult, Arc<CustomError>> {
        get_by_username(&self.pool, username).await
    }
}
