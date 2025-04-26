use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use question::{
    create::create_question_vote,
    read::{read_question_votes, read_questions},
};
use secret::{
    create::create_secret_heart,
    read::{read_secret, read_secret_hearts},
};
use sqlx::PgPool;

mod create;
mod read;
mod update;

mod selso {
    pub mod create;
    pub mod read;
    pub mod update;
}

mod question {
    pub mod create;
    pub mod read;
}

mod secret {
    pub mod create;
    pub mod read;
}

use create::create_content_rooms;
use read::{read_content_room, read_content_rooms};
use selso::{
    create::{create_selso_quiz, create_selso_vote},
    read::{read_selso_quiz, read_selso_vote},
    update::update_selso_quiz,
};
use update::update_content_room;

use super::{repository::RoomRepoImpl, usecase::RoomUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = RoomRepoImpl::new(pool.clone());
    let usecase = RoomUsecaseImpl::new(repository);

    let selso_router = Router::new()
        .route(
            "/",
            post(create_selso_quiz::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/{quiz_id}",
            put(update_selso_quiz::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/user/{user_id}",
            get(read_selso_quiz::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/{quiz_id}/vote",
            post(create_selso_vote::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/{quiz_id}/vote",
            get(read_selso_vote::<RoomUsecaseImpl<RoomRepoImpl>>),
        );
    let question_router = Router::new()
        // read_questions
        .route("/", get(read_questions::<RoomUsecaseImpl<RoomRepoImpl>>))
        .route(
            "/",
            post(create_question_vote::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/votes",
            get(read_question_votes::<RoomUsecaseImpl<RoomRepoImpl>>),
        );

    let secret_router = Router::new()
        .route(
            "/{secret_id}",
            post(create_secret_heart::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route("/", get(read_secret::<RoomUsecaseImpl<RoomRepoImpl>>))
        .route(
            "/hearts",
            get(read_secret_hearts::<RoomUsecaseImpl<RoomRepoImpl>>),
        );

    let room_router = Router::new()
        .route(
            "/",
            post(create_content_rooms::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/",
            get(read_content_rooms::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/{room_id}",
            get(read_content_room::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/{room_id}",
            put(update_content_room::<RoomUsecaseImpl<RoomRepoImpl>>),
        );

    Router::new()
        .merge(room_router)
        .nest(
            "/{room_id}",
            Router::new()
                .nest("/selso", selso_router)
                .nest("/question", question_router)
                .nest("/secret", secret_router),
        )
        .layer(Extension(Arc::new(usecase)))
}
