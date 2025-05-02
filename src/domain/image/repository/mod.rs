use std::sync::Arc;

use save::save_images;
use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::Image;

pub mod save;

pub struct ImageRepoImpl {
    pool: Arc<PgPool>,
}

pub trait ImageRepository: Send + Sync {
    async fn save_images(&self, images: Vec<Image>) -> Result<Vec<i64>, Arc<CustomError>>;
}

impl ImageRepoImpl {
    pub fn new(pool: &Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl ImageRepository for ImageRepoImpl {
    async fn save_images(&self, images: Vec<Image>) -> Result<Vec<i64>, Arc<CustomError>> {
        save_images(&self.pool, images).await
    }
}
