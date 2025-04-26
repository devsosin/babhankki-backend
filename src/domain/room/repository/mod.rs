use entity::RoomResult;
use selso::save::save_selso_quiz;
// use message::{delete::delete_message, get_list::get_messages, save::save_message};
use sqlx::PgPool;
use std::sync::Arc;

mod selso {
    // pub mod delete;
    // pub mod get_list;
    pub mod save;
}

mod entity;
mod get_by_id;
mod get_list;
mod save;

use super::entity::{Room, SelsoQuiz};
use crate::global::errors::CustomError;
use get_by_id::get_room_by_id;
use get_list::get_rooms;
use save::save_content_rooms;

pub struct RoomRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait RoomRepository: Send + Sync {
    async fn save_content_rooms(&self) -> Result<Vec<i32>, Arc<CustomError>>;
    async fn get_rooms(&self) -> Result<Vec<RoomResult>, Arc<CustomError>>;
    async fn get_room(&self, user_id: i64, room_id: i32) -> Result<RoomResult, Arc<CustomError>>;

    async fn save_selso_quiz(&self, selso_quiz: SelsoQuiz) -> Result<i64, Arc<CustomError>>;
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

    async fn get_room(&self, user_id: i64, room_id: i32) -> Result<RoomResult, Arc<CustomError>> {
        get_room_by_id(&self.pool, user_id, room_id).await
    }

    async fn save_selso_quiz(&self, selso_quiz: SelsoQuiz) -> Result<i64, Arc<CustomError>> {
        save_selso_quiz(&self.pool, selso_quiz).await
    }
}
