use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{entity::Room, repository::RoomRepository};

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
    async fn create_rooms(&self) -> Result<i32, Arc<CustomError>>;
    async fn read_chatrooms(&self) -> Result<Vec<Room>, Arc<CustomError>>;
}

impl<T> RoomUsecase for RoomUsecaseImpl<T>
where
    T: RoomRepository,
{
    async fn create_rooms(&self) -> Result<i32, Arc<CustomError>> {
        self.repository.save_chatrooms().await
    }

    async fn read_chatrooms(&self) -> Result<Vec<Room>, Arc<CustomError>> {
        self.repository.get_chatrooms().await
    }
}
