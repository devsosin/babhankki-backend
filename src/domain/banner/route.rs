use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        create::create_banner, delete::delete_banner, read::read_banners, update::update_banner,
    },
    repository::BannerRepoImpl,
    usecase::BannerUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
    let repository = BannerRepoImpl::new(pool.clone());
    let usecase = BannerUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            post(create_banner::<BannerUsecaseImpl<BannerRepoImpl>>),
        )
        .route("/", get(read_banners::<BannerUsecaseImpl<BannerRepoImpl>>))
        .route(
            "/{banner_id}",
            delete(delete_banner::<BannerUsecaseImpl<BannerRepoImpl>>),
        )
        .route(
            "/{banner_id}",
            put(update_banner::<BannerUsecaseImpl<BannerRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
