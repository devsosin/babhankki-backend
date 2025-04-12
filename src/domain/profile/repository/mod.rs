use std::sync::Arc;

use check::check_nickname;
use get_by_id::get_profile;
use save::save_profile;
use sqlx::PgPool;
use update::update_profile;

use crate::global::errors::CustomError;

use super::entity::{Profile, UpdateProfile};

mod check;
mod get_by_id;
mod save;
mod update;

pub struct ProfileRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait ProfileRepository: Send + Sync {
    async fn save_profile(&self, profile: Profile) -> Result<(), Arc<CustomError>>;
    async fn get_profile(&self, user_id: i64) -> Result<Profile, Arc<CustomError>>;
    async fn update_profile(
        &self,
        user_id: i64,
        edit_profile: UpdateProfile,
    ) -> Result<(), Arc<CustomError>>;

    async fn check_nickname(&self, nickname: &str) -> Result<(), Arc<CustomError>>;
}

impl ProfileRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl ProfileRepository for ProfileRepoImpl {
    async fn save_profile(&self, profile: Profile) -> Result<(), Arc<CustomError>> {
        save_profile(&self.pool, profile).await
    }

    async fn get_profile(&self, user_id: i64) -> Result<Profile, Arc<CustomError>> {
        get_profile(&self.pool, user_id).await
    }

    async fn update_profile(
        &self,
        user_id: i64,
        edit_profile: UpdateProfile,
    ) -> Result<(), Arc<CustomError>> {
        update_profile(&self.pool, user_id, edit_profile).await
    }

    async fn check_nickname(&self, nickname: &str) -> Result<(), Arc<CustomError>> {
        check_nickname(&self.pool, nickname).await
    }
}
