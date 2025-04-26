use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{
    dto::{response::RoomResponse, selso::request::NewSelsoQuiz},
    entity::Room,
    repository::RoomRepository,
};

pub struct RoomUsecaseImpl<T>
where
    T: RoomRepository,
{
    repository: T,
}

impl<T> RoomUsecaseImpl<T>
where
    T: RoomRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait RoomUsecase: Send + Sync {
    async fn create_rooms(&self) -> Result<Vec<i32>, Arc<CustomError>>;
    async fn read_rooms(&self) -> Result<Vec<RoomResponse>, Arc<CustomError>>;
    async fn read_room(&self, user_id: i64, room_id: i32)
    -> Result<RoomResponse, Arc<CustomError>>;

    async fn create_selso_quiz(
        &self,
        user_id: i64,
        room_id: i32,
        new_selso_quiz: &NewSelsoQuiz,
    ) -> Result<i64, Arc<CustomError>>;
}

impl<T> RoomUsecase for RoomUsecaseImpl<T>
where
    T: RoomRepository,
{
    async fn create_rooms(&self) -> Result<Vec<i32>, Arc<CustomError>> {
        self.repository.save_content_rooms().await
    }

    async fn read_rooms(&self) -> Result<Vec<RoomResponse>, Arc<CustomError>> {
        Ok(self
            .repository
            .get_rooms()
            .await?
            .iter()
            .map(|r| r.to_reponse())
            .collect())
    }

    async fn read_room(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<RoomResponse, Arc<CustomError>> {
        Ok(self
            .repository
            .get_room(user_id, room_id)
            .await?
            .to_reponse())
    }

    async fn create_selso_quiz(
        &self,
        user_id: i64,
        room_id: i32,
        new_selso_quiz: &NewSelsoQuiz,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_selso_quiz(new_selso_quiz.to_entity(room_id, user_id))
            .await
    }
}
