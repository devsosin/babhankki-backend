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

use create::create_banner;
use delete::delete_banner;
use read::read_banners;
use update::update_banner;

use super::{repository::BannerRepoImpl, usecase::BannerUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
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
