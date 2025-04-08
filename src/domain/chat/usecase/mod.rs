use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{
    dto::message::{request::NewMessage, response::MessageResponse},
    entity::ChatRoom,
    repository::ChatRepository,
};

pub struct ChatUsecaseImpl<T>
where
    T: ChatRepository,
{
    repository: T,
}

impl<T> ChatUsecaseImpl<T>
where
    T: ChatRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait ChatUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_message(
        &self,
        user_id: i64,
        chatroom_id: i32,
        new_message: &NewMessage,
    ) -> Result<i64, Arc<CustomError>>;
    async fn read_messages(
        &self,
        user_id: i64,
        chatroom_id: i32,
    ) -> Result<Vec<MessageResponse>, Arc<CustomError>>;
    async fn delete_message(&self, user_id: i64, message_id: i64) -> Result<(), Arc<CustomError>>;

    async fn create_chatrooms(&self) -> Result<i32, Arc<CustomError>>;
    async fn read_chatrooms(&self) -> Result<Vec<ChatRoom>, Arc<CustomError>>;
}

impl<T> ChatUsecase for ChatUsecaseImpl<T>
where
    T: ChatRepository,
{
    async fn create_message(
        &self,
        user_id: i64,
        chatroom_id: i32,
        new_message: &NewMessage,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_chat_message(new_message.to_entity(chatroom_id, user_id))
            .await
    }

    async fn read_messages(
        &self,
        user_id: i64,
        chatroom_id: i32,
    ) -> Result<Vec<MessageResponse>, Arc<CustomError>> {
        // 채팅방에 대한 권한 체크
        self.repository
            .get_chat_messages(user_id, chatroom_id)
            .await
    }

    async fn delete_message(&self, user_id: i64, message_id: i64) -> Result<(), Arc<CustomError>> {
        self.repository
            .delete_chat_message(message_id, user_id)
            .await
    }

    async fn create_chatrooms(&self) -> Result<i32, Arc<CustomError>> {
        self.repository.save_chatrooms().await
    }

    async fn read_chatrooms(&self) -> Result<Vec<ChatRoom>, Arc<CustomError>> {
        self.repository.get_chatrooms().await
    }
}
