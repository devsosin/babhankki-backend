use std::sync::Arc;

use get_list::get_notifications;
use save::{NotificationResult, save_notification};
use sqlx::PgPool;
use update::update_notification;

use crate::global::errors::CustomError;

use super::entity::Notification;

mod get_list;
mod save;
mod update;

pub struct NotificationRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait NotificationRepository: Send + Sync {
    async fn save_notification(
        &self,
        user_ids: Vec<i64>,
        notification: &Notification,
    ) -> Result<Vec<NotificationResult>, Arc<CustomError>>;
    async fn get_notifications(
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

impl NotificationRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl NotificationRepository for NotificationRepoImpl {
    async fn save_notification(
        &self,
        user_ids: Vec<i64>,
        notification: &Notification,
    ) -> Result<Vec<NotificationResult>, Arc<CustomError>> {
        save_notification(&self.pool, user_ids, notification).await
    }

    async fn get_notifications(
        &self,
        user_id: i64,
        page: i32,
        size: i32,
    ) -> Result<Vec<Notification>, Arc<CustomError>> {
        get_notifications(&self.pool, user_id, page, size).await
    }

    async fn update_notification(
        &self,
        user_id: i64,
        notification_id: i64,
    ) -> Result<(), Arc<CustomError>> {
        update_notification(&self.pool, user_id, notification_id).await
    }
}
