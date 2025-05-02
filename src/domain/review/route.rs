use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        create::create_review,
        question::{
            create::create_question, delete::delete_question, read::read_questions,
            update::update_question,
        },
        read::read_reviews,
    },
    repository::ReviewRepoImpl,
    usecase::ReviewUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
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
