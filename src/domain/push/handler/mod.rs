use std::sync::Arc;

use axum::{Extension, Router, routing::post};
use sqlx::PgPool;

mod create;

use create::create_push_token;

use super::{repository::PushRepoImpl, usecase::PushUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = PushRepoImpl::new(pool.clone());
    let usecase = PushUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            post(create_push_token::<PushUsecaseImpl<PushRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
