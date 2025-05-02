use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        create::create_profile,
        read::{check_nickname, read_profile},
        update::update_profile,
    },
    repository::ProfileRepoImpl,
    usecase::ProfileUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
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
