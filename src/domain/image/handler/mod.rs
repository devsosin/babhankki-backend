use std::sync::Arc;

use axum::{Extension, Router, routing::post};
use create::create_image;
// use read::read_image;
use s3::Bucket;
use sqlx::PgPool;

use super::{repository::save::SaveImageRepoImpl, usecase::create::CreateImageUsecaseImpl};

mod create;

// dyn 으로 처리할 것

pub fn create_router(pool: &Arc<PgPool>, bucket: &Arc<Bucket>) -> Router {
    // image usecase -> bucket
    let repository = SaveImageRepoImpl::new(&pool);
    let usecase = CreateImageUsecaseImpl::new(repository, bucket);

    Router::new()
        .route(
            "/",
            post(create_image::<CreateImageUsecaseImpl<SaveImageRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
