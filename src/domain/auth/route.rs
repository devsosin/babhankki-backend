use std::sync::Arc;

use axum::{Extension, Router, routing::post};
use sqlx::PgPool;

use crate::{AppState, config::jwt::AuthConfig, domain::user::repository::UserRepoImpl};

use super::{
    handler::{login::login, refresh::refresh_token},
    usecase::AuthUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>, auth_config: &Arc<AuthConfig>) -> Router<AppState> {
    let user_repository = UserRepoImpl::new(pool.clone());
    let usecase = AuthUsecaseImpl::new(user_repository);

    Router::new()
        .route("/login", post(login::<AuthUsecaseImpl<UserRepoImpl>>))
        .route(
            "/refresh",
            post(refresh_token::<AuthUsecaseImpl<UserRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
        .layer(Extension(auth_config.clone()))
}
