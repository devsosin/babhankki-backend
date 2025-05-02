use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        create::create_content, delete::delete_content, read::read_contents, update::update_content,
    },
    repository::ContentRepoImpl,
    usecase::ContentUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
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
