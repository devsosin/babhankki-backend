use std::sync::Arc;

use chrono::NaiveDate;

use crate::global::errors::CustomError;

use super::{
    dto::request::NewMatchingQueue, entity::MatchingQueue, repository::MatchingRepository,
};

pub struct MatchingUsecaseImpl<T>
where
    T: MatchingRepository,
{
    repository: T,
}

impl<T> MatchingUsecaseImpl<T>
where
    T: MatchingRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait MatchingUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_queue(
        &self,
        user_id: i64,
        new_queue: &NewMatchingQueue,
    ) -> Result<i32, Arc<CustomError>>;
    async fn read_queues(
        &self,
        target_dt: NaiveDate,
    ) -> Result<Vec<MatchingQueue>, Arc<CustomError>>;
    async fn delete_queue(&self, user_id: i64, queue_id: i32) -> Result<(), Arc<CustomError>>;
}

impl<T> MatchingUsecase for MatchingUsecaseImpl<T>
where
    T: MatchingRepository,
{
    async fn create_queue(
        &self,
        user_id: i64,
        new_queue: &NewMatchingQueue,
    ) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_matching_queue(new_queue.to_entity(user_id))
            .await
    }

    async fn delete_queue(&self, user_id: i64, queue_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository
            .delete_matching_queue(user_id, queue_id)
            .await
    }

    async fn read_queues(
        &self,
        target_dt: NaiveDate,
    ) -> Result<Vec<MatchingQueue>, Arc<CustomError>> {
        self.repository.get_matching_queues(target_dt).await
    }
}
