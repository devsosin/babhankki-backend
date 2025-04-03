use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{get, put},
};
use sqlx::PgPool;

mod read;
mod update;

use read::read_notifications;
use update::update_notification;

use super::{repository::NotificationRepoImpl, usecase::NotificationUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = NotificationRepoImpl::new(pool.clone());
    let usecase = NotificationUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            get(read_notifications::<NotificationUsecaseImpl<NotificationRepoImpl>>),
        )
        .route(
            "/{notification_id}",
            put(update_notification::<NotificationUsecaseImpl<NotificationRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
