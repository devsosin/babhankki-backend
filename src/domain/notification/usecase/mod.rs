use std::sync::Arc;

use validator::Validate;

use crate::global::{
    api::fcm::{NotificationData, PushData, send_push_notification},
    errors::CustomError,
};

use super::{
    dto::request::NewNotification, entity::Notification, repository::NotificationRepository,
};

pub struct NotificationUsecaseImpl<T>
where
    T: NotificationRepository,
{
    repository: T,
}

impl<T> NotificationUsecaseImpl<T>
where
    T: NotificationRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait NotificationUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_notification(
        &self,
        user_id: i64,
        new_notification: &NewNotification,
    ) -> Result<i64, Arc<CustomError>>;
    async fn read_notifications(
        &self,
        user_id: i64,
        page: i32,
        size: i32,
    ) -> Result<Vec<Notification>, Arc<CustomError>>;
    async fn update_notification(
        &self,
        user_id: i64,
        notification_id: i64,
    ) -> Result<(), Arc<CustomError>>;
}

impl<T> NotificationUsecase for NotificationUsecaseImpl<T>
where
    T: NotificationRepository,
{
    async fn create_notification(
        &self,
        user_id: i64,
        new_notification: &NewNotification,
    ) -> Result<i64, Arc<CustomError>> {
        if let Err(e) = new_notification.validate() {
            return Err(Arc::new(CustomError::ValidationError(e.to_string())));
        }

        let result = self
            .repository
            .save_notification(new_notification.to_entity(user_id))
            .await;

        match result {
            Ok(id) => {
                // user_id로 token 가져와서 보내기
                let noti_data = NotificationData::new("title".to_string(), "body".to_string());
                let push_data = PushData::new("link".to_string(), id.to_string());
                // 여기서 에러나면..?
                send_push_notification("", noti_data, push_data, "access_token").await?;

                return Ok(id);
            }
            Err(e) => Err(e),
        }
    }

    async fn read_notifications(
        &self,
        user_id: i64,
        page: i32,
        size: i32,
    ) -> Result<Vec<Notification>, Arc<CustomError>> {
        self.repository.get_notifications(user_id, page, size).await
    }

    async fn update_notification(
        &self,
        user_id: i64,
        notification_id: i64,
    ) -> Result<(), Arc<CustomError>> {
        self.repository
            .update_notification(user_id, notification_id)
            .await
    }
}
