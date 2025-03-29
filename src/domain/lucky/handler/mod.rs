use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use create::create_lucky;
use delete::delete_lucky;
use read::read_luckys;
use sqlx::PgPool;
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
        .layer(Extension(Arc::new(usecase)))
}
