use std::sync::Arc;

use delete::delete_banner;
use get_list::get_banners;
use save::save_banner;
use sqlx::PgPool;
use update::update_banner;

use crate::global::errors::CustomError;

use super::entity::Banner;

mod delete;
mod get_list;
mod save;
mod update;

pub struct BannerRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait BannerRepository: Send + Sync {
    async fn save_banner(&self, banner: Banner) -> Result<i32, Arc<CustomError>>;
    async fn get_banners(&self, is_active: &Option<bool>) -> Result<Vec<Banner>, Arc<CustomError>>;
    async fn delete_banner(&self, banner_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_banner(&self, banner_id: i32) -> Result<(), Arc<CustomError>>;
}

impl BannerRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl BannerRepository for BannerRepoImpl {
    async fn save_banner(&self, banner: Banner) -> Result<i32, Arc<CustomError>> {
        save_banner(&self.pool, banner).await
    }

    async fn get_banners(&self, is_active: &Option<bool>) -> Result<Vec<Banner>, Arc<CustomError>> {
        get_banners(&self.pool, is_active).await
    }

    async fn delete_banner(&self, banner_id: i32) -> Result<(), Arc<CustomError>> {
        delete_banner(&self.pool, banner_id).await
    }

    async fn update_banner(&self, banner_id: i32) -> Result<(), Arc<CustomError>> {
        update_banner(&self.pool, banner_id).await
    }
}
