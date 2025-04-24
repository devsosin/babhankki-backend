use get_list::get_chatrooms;
// use message::{delete::delete_message, get_list::get_messages, save::save_message};
use sqlx::PgPool;
use std::sync::Arc;

mod content {
    // pub mod delete;
    // pub mod get_list;
    // pub mod save;
}

mod get_list;
mod save;

use super::{
    dto::content::response::MessageResponse,
    entity::{Room, RoomContent},
};
use crate::global::errors::CustomError;
use save::save_chatrooms;

pub struct RoomRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait RoomRepository: Send + Sync {
    async fn save_chatrooms(&self) -> Result<i32, Arc<CustomError>>;
    async fn get_chatrooms(&self) -> Result<Vec<Room>, Arc<CustomError>>;
}

impl RoomRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl RoomRepository for RoomRepoImpl {
    async fn save_chatrooms(&self) -> Result<i32, Arc<CustomError>> {
        save_chatrooms(&self.pool).await
    }

    async fn get_chatrooms(&self) -> Result<Vec<Room>, Arc<CustomError>> {
        get_chatrooms(&self.pool).await
    }
}
