use get_list::get_chatrooms;
use message::{delete::delete_message, get_list::get_messages, save::save_message};
use sqlx::PgPool;
use std::sync::Arc;

mod message {
    pub mod delete;
    pub mod get_list;
    pub mod save;
}

mod get_list;
mod save;

use super::{
    dto::message::response::MessageResponse,
    entity::{ChatMessage, ChatRoom},
};
use crate::global::errors::CustomError;
use save::save_chatrooms;

pub struct ChatRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait ChatRepository: Send + Sync {
    async fn save_chatrooms(&self) -> Result<i32, Arc<CustomError>>;
    async fn get_chatrooms(&self) -> Result<Vec<ChatRoom>, Arc<CustomError>>;

    async fn save_chat_message(&self, message: ChatMessage) -> Result<i64, Arc<CustomError>>;
    async fn get_chat_messages(
        &self,
        user_id: i64,
        chatroom_id: i32,
    ) -> Result<Vec<MessageResponse>, Arc<CustomError>>;
    async fn delete_chat_message(
        &self,
        message_id: i64,
        user_id: i64,
    ) -> Result<(), Arc<CustomError>>;
}

impl ChatRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl ChatRepository for ChatRepoImpl {
    async fn save_chatrooms(&self) -> Result<i32, Arc<CustomError>> {
        save_chatrooms(&self.pool).await
    }

    async fn save_chat_message(&self, message: ChatMessage) -> Result<i64, Arc<CustomError>> {
        save_message(&self.pool, message).await
    }

    async fn get_chat_messages(
        &self,
        user_id: i64,
        chatroom_id: i32,
    ) -> Result<Vec<MessageResponse>, Arc<CustomError>> {
        get_messages(&self.pool, user_id, chatroom_id).await
    }

    async fn delete_chat_message(
        &self,
        message_id: i64,
        user_id: i64,
    ) -> Result<(), Arc<CustomError>> {
        delete_message(&self.pool, message_id, user_id).await
    }

    async fn get_chatrooms(&self) -> Result<Vec<ChatRoom>, Arc<CustomError>> {
        get_chatrooms(&self.pool).await
    }
}
