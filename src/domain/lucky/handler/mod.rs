use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use sqlx::PgPool;

use create::{allocate_lucky, create_lucky};
use delete::delete_lucky;
use read::{get_today_lucky, read_luckys};
use update::update_lucky;

mod create;
mod delete;
mod read;
mod update;

use super::{repository::LuckyRepoImpl, usecase::LuckyUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = LuckyRepoImpl::new(pool.clone());
    let usecase = LuckyUsecaseImpl::new(repository);

    Router::new()
        .route("/", post(create_lucky::<LuckyUsecaseImpl<LuckyRepoImpl>>))
        .route("/", get(read_luckys::<LuckyUsecaseImpl<LuckyRepoImpl>>))
        .route(
            "/{lucky_id}",
            delete(delete_lucky::<LuckyUsecaseImpl<LuckyRepoImpl>>),
        )
        .route(
            "/{lucky_id}",
            put(update_lucky::<LuckyUsecaseImpl<LuckyRepoImpl>>),
        )
        .route(
            "/allocate",
            post(allocate_lucky::<LuckyUsecaseImpl<LuckyRepoImpl>>),
        )
        .route(
            "/today",
            get(get_today_lucky::<LuckyUsecaseImpl<LuckyRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
