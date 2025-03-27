use std::sync::Arc;

use delete::delete_content;
use get_list::get_contents;
use save::save_content;
use sqlx::PgPool;
use update::update_content;

use crate::global::errors::CustomError;

use super::entity::Content;

mod delete;
mod get_list;
mod save;
mod update;

pub struct ContentRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait ContentRepository: Send + Sync {
    async fn save_content(&self, content: Content) -> Result<i32, Arc<CustomError>>;
    async fn get_contents(&self) -> Result<Vec<Content>, Arc<CustomError>>;
    async fn delete_content(&self, content_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_content(&self, content_id: i32) -> Result<(), Arc<CustomError>>;
}

impl ContentRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl ContentRepository for ContentRepoImpl {
    async fn save_content(&self, content: Content) -> Result<i32, Arc<CustomError>> {
        save_content(&self.pool, content).await
    }
    async fn get_contents(&self) -> Result<Vec<Content>, Arc<CustomError>> {
        get_contents(&self.pool).await
    }

    async fn delete_content(&self, content_id: i32) -> Result<(), Arc<CustomError>> {
        delete_content(&self.pool, content_id).await
    }

    async fn update_content(&self, content_id: i32) -> Result<(), Arc<CustomError>> {
        update_content(&self.pool, content_id).await
    }
}
