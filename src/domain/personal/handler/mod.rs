use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use create::create_test;
use question::{
    create::create_question, delete::delete_question, read::read_questions, update::update_question,
};
use read::read_test;
use sqlx::PgPool;

mod question {
    pub mod create;
    pub mod delete;
    pub mod read;
    pub mod update;
}

mod create;
mod read;

use super::{repository::PersonalRepoImpl, usecase::PersonalUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = PersonalRepoImpl::new(pool.clone());
    let usecase = PersonalUsecaseImpl::new(repository);

    let question_router = Router::new()
        .route(
            "/",
            post(create_question::<PersonalUsecaseImpl<PersonalRepoImpl>>),
        )
        .route(
            "/",
            get(read_questions::<PersonalUsecaseImpl<PersonalRepoImpl>>),
        )
        .route(
            "/{question_id}",
            delete(delete_question::<PersonalUsecaseImpl<PersonalRepoImpl>>),
        )
        .route(
            "/{question_id}",
            put(update_question::<PersonalUsecaseImpl<PersonalRepoImpl>>),
        );

    let test_router = Router::new()
        .route(
            "/",
            post(create_test::<PersonalUsecaseImpl<PersonalRepoImpl>>),
        )
        .route("/", get(read_test::<PersonalUsecaseImpl<PersonalRepoImpl>>));

    Router::new()
        .merge(test_router)
        .nest("/question", question_router)
        .layer(Extension(Arc::new(usecase)))
}
