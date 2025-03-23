use std::sync::Arc;

use s3::Bucket;

use crate::{
    domain::image::{
        dto::{req::NewImage, res::PresignedUrl},
        entity::Image,
        repository::save::SaveImageRepo,
    },
    global::{api::s3::presign_url, errors::CustomError, utils::get_uuid},
};

pub struct CreateImageUsecaseImpl<T>
where
    T: SaveImageRepo,
{
    repository: T,
    bucket: Arc<Bucket>,
}

pub trait CreateImageUsecase: Send + Sync {
    async fn create_image(&self, image: NewImage) -> Result<Vec<PresignedUrl>, Box<CustomError>>;
}

impl<T> CreateImageUsecaseImpl<T>
where
    T: SaveImageRepo,
{
    pub fn new(repository: T, bucket: &Arc<Bucket>) -> Self {
        Self {
            repository,
            bucket: bucket.clone(),
        }
    }
}

impl<T> CreateImageUsecase for CreateImageUsecaseImpl<T>
where
    T: SaveImageRepo,
{
    async fn create_image(&self, image: NewImage) -> Result<Vec<PresignedUrl>, Box<CustomError>> {
        create_image(&self.repository, &self.bucket, image).await
    }
}

pub async fn create_image<T>(
    repository: &T,
    bucket: &Bucket,
    image: NewImage,
) -> Result<Vec<PresignedUrl>, Box<CustomError>>
where
    T: SaveImageRepo,
{
    let mut urls = Vec::with_capacity(1);
    let mut images = Vec::with_capacity(1);

    let ext = image.get_file_name().split(".").last().unwrap();
    let image_key = format!("{:?}.{}", get_uuid(), ext);

    let url = presign_url(&image_key, "image").await?;
    urls.push(url);
    images.push(Image::new(image.get_file_name().to_string(), image_key));

    match repository.save_images(images).await {
        Ok(ids) => {
            let datas: Vec<PresignedUrl> = ids
                .into_iter()
                .enumerate()
                .map(|(i, id)| PresignedUrl::new(id, urls[i].to_string()))
                .collect();
            Ok(datas)
        }
        Err(e) => Err(e),
    }
}
