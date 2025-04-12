use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{get, post, put},
};
use create::create_profile;
use sqlx::PgPool;

mod create;
mod read;
mod update;

use read::{check_nickname, read_profile};
use update::update_profile;

use super::{repository::ProfileRepoImpl, usecase::ProfileUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = ProfileRepoImpl::new(pool.clone());
    let usecase = ProfileUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            post(create_profile::<ProfileUsecaseImpl<ProfileRepoImpl>>),
        )
        .route(
            "/",
            get(read_profile::<ProfileUsecaseImpl<ProfileRepoImpl>>),
        )
        .route(
            "/check",
            get(check_nickname::<ProfileUsecaseImpl<ProfileRepoImpl>>),
        )
        .route(
            "/",
            put(update_profile::<ProfileUsecaseImpl<ProfileRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
