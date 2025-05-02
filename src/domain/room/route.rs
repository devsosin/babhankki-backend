use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        create::create_content_rooms,
        question::{
            create::create_question_vote,
            read::{read_question_votes, read_questions},
        },
        read::{read_content_room, read_content_rooms},
        secret::{
            create::create_secret_heart,
            read::{read_no_hearts_secrets, read_secret, read_secret_hearts, read_unsend_secrets},
            update::{send_no_heart, send_secret_heart},
        },
        selso::{
            create::{create_selso_quiz, create_selso_vote},
            read::{read_selso_quiz, read_selso_vote},
            update::update_selso_quiz,
        },
        update::update_content_room,
    },
    repository::RoomRepoImpl,
    usecase::RoomUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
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

    let admin_secret_router = Router::new()
        .route(
            "/secret/unsend",
            get(read_unsend_secrets::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/secret/no-heart",
            get(read_no_hearts_secrets::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/secret/send/{secret_heart_id}",
            put(send_secret_heart::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/secret/send/no-heart/{user_id}",
            put(send_no_heart::<RoomUsecaseImpl<RoomRepoImpl>>),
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
        .merge(admin_secret_router)
        .layer(Extension(Arc::new(usecase)))
}
