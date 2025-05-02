use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{dto::request::NewPushToken, entity::PushToken, repository::PushRepository};

pub struct PushUsecaseImpl<T>
where
    T: PushRepository,
{
    repository: T,
}

impl<T> PushUsecaseImpl<T>
where
    T: PushRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait PushUsecase: Send + Sync {
    async fn create_push_token(
        &self,
        user_id: i64,
        new_push_token: &NewPushToken,
    ) -> Result<i64, Arc<CustomError>>;
    // async fn read_push_tokens(&self) -> Result<Vec<PushToken>, Arc<CustomError>>;
}

impl<T> PushUsecase for PushUsecaseImpl<T>
where
    T: PushRepository,
{
    async fn create_push_token(
        &self,
        user_id: i64,
        new_push_token: &NewPushToken,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_push_token(new_push_token.to_entity(user_id))
            .await
    }

    // async fn read_push_tokens(&self) -> Result<Vec<PushToken>, Arc<CustomError>> {
    //     self.repository.get_push_tokens().await
    // }
}
