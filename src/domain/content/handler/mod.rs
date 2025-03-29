use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use sqlx::PgPool;

mod create;
mod delete;
mod read;
mod update;

use create::create_content;
use delete::delete_content;
use read::read_contents;
use update::update_content;

use super::{repository::ContentRepoImpl, usecase::ContentUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = ContentRepoImpl::new(pool.clone());
    let usecase = ContentUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            post(create_content::<ContentUsecaseImpl<ContentRepoImpl>>),
        )
        .route(
            "/",
            get(read_contents::<ContentUsecaseImpl<ContentRepoImpl>>),
        )
        .route(
            "/{content_id}",
            delete(delete_content::<ContentUsecaseImpl<ContentRepoImpl>>),
        )
        .route(
            "/{content_id}",
            put(update_content::<ContentUsecaseImpl<ContentRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
