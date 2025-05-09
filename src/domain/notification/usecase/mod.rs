use futures::future::join_all;
use std::sync::Arc;

use validator::Validate;

use crate::{
    SharedTokenManager,
    global::{api::fcm::send_push_notification, errors::CustomError},
};

use super::{
    dto::request::NewNotification, entity::Notification, repository::NotificationRepository,
};

pub struct NotificationUsecaseImpl<T>
where
    T: NotificationRepository,
{
    repository: T,
    token_manager: Option<SharedTokenManager>,
}

impl<T> NotificationUsecaseImpl<T>
where
    T: NotificationRepository,
{
    pub fn new(repository: T, token_manager: Option<SharedTokenManager>) -> Self {
        Self {
            repository,
            token_manager,
        }
    }

    async fn get_access_token(&self) -> String {
        let mut token_manager_guard = self.token_manager.as_ref().unwrap().lock().await;
        token_manager_guard.get_token().await.unwrap()
    }
}

pub trait NotificationUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_notifications(
        &self,
        user_ids: Vec<i64>,
        new_notification: &NewNotification,
    ) -> Result<(), Arc<CustomError>>;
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
    async fn create_notifications(
        &self,
        user_ids: Vec<i64>,
        new_notification: &NewNotification,
    ) -> Result<(), Arc<CustomError>> {
        if let Err(e) = new_notification.validate() {
            return Err(Arc::new(CustomError::ValidationError(e.to_string())));
        }

        let notification = new_notification.to_entity();
        let result = self
            .repository
            .save_notification(user_ids, &notification)
            .await;

        match result {
            Ok(notis) => {
                let access_token = self.get_access_token().await;
                join_all(notis.iter().map(|n| {
                    let noti_data = notification.to_noti_data().unwrap();
                    let push_data = notification.to_push_data(n.get_id()).unwrap();
                    send_push_notification(n.get_token(), noti_data, push_data, &access_token)
                }))
                .await;

                Ok(())
            }
            Err(e) => {
                tracing::error!("notification error: {:?}", e);
                Err(e)
            }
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
