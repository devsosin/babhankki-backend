use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{get, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{read::read_notifications, update::update_notification},
    repository::NotificationRepoImpl,
    usecase::NotificationUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
    let repository = NotificationRepoImpl::new(pool.clone());
    let usecase = NotificationUsecaseImpl::new(repository, None);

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
