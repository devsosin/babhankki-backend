use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        answer::{
            create::create_answer, delete::delete_answer, read::read_answers, update::update_answer,
        },
        create::create_review,
        read::{read_review, read_reviews},
    },
    repository::ReviewRepoImpl,
    usecase::ReviewUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
    let repository = ReviewRepoImpl::new(pool.clone());
    let usecase = ReviewUsecaseImpl::new(repository);

    let answer_router = Router::new()
        .route(
            "/",
            post(create_answer::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        )
        .route("/", get(read_answers::<ReviewUsecaseImpl<ReviewRepoImpl>>))
        .route(
            "/{answer_id}",
            delete(delete_answer::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        )
        .route(
            "/{answer_id}",
            put(update_answer::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        );

    let review_router = Router::new()
        .route(
            // 실제로는 matching_id
            "/{review_id}",
            post(create_review::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        )
        .route("/", get(read_reviews::<ReviewUsecaseImpl<ReviewRepoImpl>>))
        .route(
            "/{review_id}",
            get(read_review::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        );

    Router::new()
        .merge(review_router)
        .nest("/answer", answer_router)
        .layer(Extension(Arc::new(usecase)))
}
