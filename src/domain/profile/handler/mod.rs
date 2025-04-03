use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{get, put},
};
use sqlx::PgPool;

mod read;
mod update;

use read::read_profile;
use update::update_profile;

use super::{repository::ProfileRepoImpl, usecase::ProfileUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = ProfileRepoImpl::new(pool.clone());
    let usecase = ProfileUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            get(read_profile::<ProfileUsecaseImpl<ProfileRepoImpl>>),
        )
        .route(
            "/",
            put(update_profile::<ProfileUsecaseImpl<ProfileRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
