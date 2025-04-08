use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{dto::request::NewBanner, entity::Banner, repository::BannerRepository};

pub struct BannerUsecaseImpl<T>
where
    T: BannerRepository,
{
    repository: T,
}

impl<T> BannerUsecaseImpl<T>
where
    T: BannerRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait BannerUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_banner(&self, new_banner: &NewBanner) -> Result<i32, Arc<CustomError>>;
    async fn read_banners(&self, is_active: &Option<bool>)
    -> Result<Vec<Banner>, Arc<CustomError>>;
    async fn delete_banner(&self, banner_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_banner(&self, banner_id: i32) -> Result<(), Arc<CustomError>>;
}

impl<T> BannerUsecase for BannerUsecaseImpl<T>
where
    T: BannerRepository,
{
    async fn create_banner(&self, new_banner: &NewBanner) -> Result<i32, Arc<CustomError>> {
        self.repository.save_banner(new_banner.to_entity()).await
    }

    async fn read_banners(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<Banner>, Arc<CustomError>> {
        self.repository.get_banners(is_active).await
    }

    async fn delete_banner(&self, banner_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_banner(banner_id).await
    }

    async fn update_banner(&self, banner_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_banner(banner_id).await
    }
}
