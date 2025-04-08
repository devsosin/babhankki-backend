use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{dto::request::NewLucky, entity::Lucky, repository::LuckyRepository};

pub struct LuckyUsecaseImpl<T>
where
    T: LuckyRepository,
{
    repository: T,
}

impl<T> LuckyUsecaseImpl<T>
where
    T: LuckyRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait LuckyUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_lucky(&self, new_lucky: &NewLucky) -> Result<i32, Arc<CustomError>>;
    async fn read_luckys(&self) -> Result<Vec<Lucky>, Arc<CustomError>>;
    async fn delete_lucky(&self, lucky_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_lucky(&self, lucky_id: i32) -> Result<(), Arc<CustomError>>;
    async fn allocate_lucky(&self) -> Result<Vec<i64>, Arc<CustomError>>;
    async fn get_today_lucky(&self, user_id: i64) -> Result<Lucky, Arc<CustomError>>;
}

impl<T> LuckyUsecase for LuckyUsecaseImpl<T>
where
    T: LuckyRepository,
{
    async fn create_lucky(&self, new_lucky: &NewLucky) -> Result<i32, Arc<CustomError>> {
        self.repository.save_lucky(new_lucky.to_entity()).await
    }

    async fn read_luckys(&self) -> Result<Vec<Lucky>, Arc<CustomError>> {
        self.repository.get_luckys().await
    }

    async fn delete_lucky(&self, lucky_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_lucky(lucky_id).await
    }

    async fn update_lucky(&self, lucky_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_lucky(lucky_id).await
    }

    async fn allocate_lucky(&self) -> Result<Vec<i64>, Arc<CustomError>> {
        self.repository.save_today_lucky().await
    }

    async fn get_today_lucky(&self, user_id: i64) -> Result<Lucky, Arc<CustomError>> {
        self.repository.get_today_lucky(user_id).await
    }
}
