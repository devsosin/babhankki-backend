use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{dto::request::NewContent, entity::Content, repository::ContentRepository};

pub struct ContentUsecaseImpl<T>
where
    T: ContentRepository,
{
    repository: T,
}

impl<T> ContentUsecaseImpl<T>
where
    T: ContentRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait ContentUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_content(&self, new_content: &NewContent) -> Result<i32, Arc<CustomError>>;
    async fn read_contents(&self) -> Result<Vec<Content>, Arc<CustomError>>;
    async fn delete_content(&self, content_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_content(&self, content_id: i32) -> Result<(), Arc<CustomError>>;
}

impl<T> ContentUsecase for ContentUsecaseImpl<T>
where
    T: ContentRepository,
{
    async fn create_content(&self, new_content: &NewContent) -> Result<i32, Arc<CustomError>> {
        self.repository.save_content(new_content.to_entity()).await
    }

    async fn read_contents(&self) -> Result<Vec<Content>, Arc<CustomError>> {
        self.repository.get_contents().await
    }

    async fn delete_content(&self, content_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_content(content_id).await
    }

    async fn update_content(&self, content_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_content(content_id).await
    }
}
