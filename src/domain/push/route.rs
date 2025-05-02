use std::sync::Arc;

use axum::{Extension, Router, routing::post};
use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::create::create_push_token, repository::PushRepoImpl, usecase::PushUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
    let repository = PushRepoImpl::new(pool.clone());
    let usecase = PushUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            post(create_push_token::<PushUsecaseImpl<PushRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
