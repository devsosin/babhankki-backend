use std::sync::Arc;

use axum::{Extension, Router, routing::post};
use s3::Bucket;
use sqlx::PgPool;

use crate::AppState;

use super::{handler::create::create_image, repository::ImageRepoImpl, usecase::ImageUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>, bucket: &Arc<Bucket>) -> Router<AppState> {
    // image usecase -> bucket
    let repository = ImageRepoImpl::new(&pool);
    let usecase = ImageUsecaseImpl::new(repository, bucket);

    Router::new()
        .route("/", post(create_image))
        .layer(Extension(Arc::new(usecase)))
}
