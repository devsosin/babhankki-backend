use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{dto::request::EditProfile, entity::Profile, repository::ProfileRepository};

pub struct ProfileUsecaseImpl<T>
where
    T: ProfileRepository,
{
    repository: T,
}

impl<T> ProfileUsecaseImpl<T>
where
    T: ProfileRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait ProfileUsecase: Send + Sync {
    // reqDto, resDto
    async fn read_profile(&self, user_id: i64) -> Result<Profile, Arc<CustomError>>;
    async fn update_profile(
        &self,
        user_id: i64,
        edit_profile: EditProfile,
    ) -> Result<(), Arc<CustomError>>;
}

impl<T> ProfileUsecase for ProfileUsecaseImpl<T>
where
    T: ProfileRepository,
{
    async fn read_profile(&self, user_id: i64) -> Result<Profile, Arc<CustomError>> {
        self.repository.get_profile(user_id).await
    }

    async fn update_profile(
        &self,
        user_id: i64,
        edit_profile: EditProfile,
    ) -> Result<(), Arc<CustomError>> {
        self.repository
            .update_profile(user_id, edit_profile.to_update())
            .await
    }
}
