use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        create::create_test,
        question::{
            create::create_question, delete::delete_question, read::read_questions,
            update::update_question,
        },
        read::read_test,
    },
    repository::PersonalRepoImpl,
    usecase::PersonalUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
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
