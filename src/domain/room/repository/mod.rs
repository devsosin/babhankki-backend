use content::save::save_room_content;
use entity::RoomResult;
use get_list::get_rooms;
// use message::{delete::delete_message, get_list::get_messages, save::save_message};
use sqlx::PgPool;
use std::sync::Arc;

mod content {
    // pub mod delete;
    // pub mod get_list;
    pub mod save;
}

mod entity;
mod get_list;
mod save;

use super::entity::{Room, RoomContent};
use crate::global::errors::CustomError;
use save::save_content_rooms;

pub struct RoomRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait RoomRepository: Send + Sync {
    async fn save_content_rooms(&self) -> Result<Vec<i32>, Arc<CustomError>>;
    async fn get_rooms(&self) -> Result<Vec<RoomResult>, Arc<CustomError>>;

    async fn save_room_content(&self, room_content: RoomContent) -> Result<i64, Arc<CustomError>>;
}

impl RoomRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl RoomRepository for RoomRepoImpl {
    async fn save_content_rooms(&self) -> Result<Vec<i32>, Arc<CustomError>> {
        save_content_rooms(&self.pool).await
    }

    async fn get_rooms(&self) -> Result<Vec<RoomResult>, Arc<CustomError>> {
        get_rooms(&self.pool).await
    }

    async fn save_room_content(&self, room_content: RoomContent) -> Result<i64, Arc<CustomError>> {
        save_room_content(&self.pool, room_content).await
    }
}
