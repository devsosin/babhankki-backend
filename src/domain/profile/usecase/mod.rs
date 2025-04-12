use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{
    dto::request::{EditProfile, NewProfile},
    entity::Profile,
    repository::ProfileRepository,
};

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
    async fn create_profile(
        &self,
        user_id: i64,
        new_profile: &NewProfile,
    ) -> Result<(), Arc<CustomError>>;
    async fn read_profile(&self, user_id: i64) -> Result<Profile, Arc<CustomError>>;
    async fn update_profile(
        &self,
        user_id: i64,
        edit_profile: EditProfile,
    ) -> Result<(), Arc<CustomError>>;
    async fn check_nickname(&self, nickname: &str) -> Result<(), Arc<CustomError>>;
}

impl<T> ProfileUsecase for ProfileUsecaseImpl<T>
where
    T: ProfileRepository,
{
    async fn create_profile(
        &self,
        user_id: i64,
        new_profile: &NewProfile,
    ) -> Result<(), Arc<CustomError>> {
        self.repository
            .save_profile(new_profile.to_entity(user_id))
            .await
    }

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

    async fn check_nickname(&self, nickname: &str) -> Result<(), Arc<CustomError>> {
        self.repository.check_nickname(nickname).await
    }
}
