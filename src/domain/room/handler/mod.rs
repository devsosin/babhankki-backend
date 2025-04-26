use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post},
};
use sqlx::PgPool;

mod create;
mod read;

mod selso {
    pub mod create;
}

use create::create_content_rooms;
use read::{read_content_room, read_content_rooms};
use selso::create::create_selso_quiz;

use super::{repository::RoomRepoImpl, usecase::RoomUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = RoomRepoImpl::new(pool.clone());
    let usecase = RoomUsecaseImpl::new(repository);

    let selso_router = Router::new().route(
        "/",
        post(create_selso_quiz::<RoomUsecaseImpl<RoomRepoImpl>>),
    );
    let question_router = Router::new();
    let secret_router = Router::new();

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
