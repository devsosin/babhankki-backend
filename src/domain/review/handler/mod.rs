use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use create::create_review;
use question::{
    create::create_question, delete::delete_question, read::read_questions, update::update_question,
};
use read::read_reviews;
use sqlx::PgPool;

mod question {
    pub mod create;
    pub mod delete;
    pub mod read;
    pub mod update;
}

mod create;
mod read;

use super::{repository::ReviewRepoImpl, usecase::ReviewUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = ReviewRepoImpl::new(pool.clone());
    let usecase = ReviewUsecaseImpl::new(repository);

    let question_router = Router::new()
        .route(
            "/",
            post(create_question::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        )
        .route(
            "/",
            get(read_questions::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        )
        .route(
            "/{question_id}",
            delete(delete_question::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        )
        .route(
            "/{question_id}",
            put(update_question::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        );

    let review_router = Router::new()
        .route(
            "/{matching_id}",
            post(create_review::<ReviewUsecaseImpl<ReviewRepoImpl>>),
        )
        .route("/", get(read_reviews::<ReviewUsecaseImpl<ReviewRepoImpl>>));

    Router::new()
        .merge(review_router)
        .nest("/question", question_router)
        .layer(Extension(Arc::new(usecase)))
}
