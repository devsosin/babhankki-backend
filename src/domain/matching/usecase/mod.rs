use std::sync::Arc;

use chrono::NaiveDate;

use crate::global::errors::CustomError;

use super::{
    dto::{queue::request::NewMatchingQueue, request::NewMatching},
    entity::{Matching, MatchingQueue},
    repository::MatchingRepository,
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

    async fn create_matching(&self, new_matching: &NewMatching) -> Result<i32, Arc<CustomError>>;
    async fn read_matchings(
        &self,
        user_id: i64,
        month: i32,
    ) -> Result<Vec<Matching>, Arc<CustomError>>;
    async fn read_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<Matching, Arc<CustomError>>;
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

    async fn create_matching(&self, new_matching: &NewMatching) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_matching(new_matching.to_entity())
            .await
    }

    async fn read_matchings(
        &self,
        user_id: i64,
        month: i32,
    ) -> Result<Vec<Matching>, Arc<CustomError>> {
        self.repository.get_matchings(user_id, month).await
    }

    async fn read_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<Matching, Arc<CustomError>> {
        self.repository.get_matching(user_id, matching_id).await
    }
}
