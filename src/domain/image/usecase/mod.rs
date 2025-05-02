use std::sync::Arc;

use create::create_image;
use s3::Bucket;

use crate::global::errors::CustomError;

use super::{
    dto::{request::NewImage, response::PresignedUrl},
    repository::ImageRepository,
};

pub mod create;

pub struct ImageUsecaseImpl<T>
where
    T: ImageRepository,
{
    repository: T,
    bucket: Arc<Bucket>,
}

pub trait ImageUsecase: Send + Sync {
    async fn create_image(&self, image: &NewImage) -> Result<Vec<PresignedUrl>, Arc<CustomError>>;
}

impl<T> ImageUsecaseImpl<T>
where
    T: ImageRepository,
{
    pub fn new(repository: T, bucket: &Arc<Bucket>) -> Self {
        Self {
            repository,
            bucket: bucket.clone(),
        }
    }
}

impl<T> ImageUsecase for ImageUsecaseImpl<T>
where
    T: ImageRepository,
{
    async fn create_image(&self, image: &NewImage) -> Result<Vec<PresignedUrl>, Arc<CustomError>> {
        create_image(&self.repository, &self.bucket, image).await
    }
}
