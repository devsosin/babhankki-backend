use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{
    dto::{content::request::NewRoomContent, response::RoomResponse},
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

    async fn create_room_content(
        &self,
        room_id: i32,
        new_rc: &NewRoomContent,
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

    async fn create_room_content(
        &self,
        room_id: i32,
        new_rc: &NewRoomContent,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_room_content(new_rc.to_entity(room_id))
            .await
    }
}
