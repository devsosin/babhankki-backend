use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post},
};
use content::create::create_room_content;
use sqlx::PgPool;

mod content {
    pub mod create;
    // pub mod delete;
    // pub mod read;
}

mod create;
mod read;

// use content::{create::create_message, delete::delete_message, read::read_messages};
use create::create_content_rooms;
use read::read_content_rooms;

use super::{repository::RoomRepoImpl, usecase::RoomUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = RoomRepoImpl::new(pool.clone());
    let usecase = RoomUsecaseImpl::new(repository);

    let content_router = Router::new().route(
        "/",
        post(create_room_content::<RoomUsecaseImpl<RoomRepoImpl>>),
    );

    let answer_router = Router::new();

    let room_router = Router::new()
        .route(
            "/",
            post(create_content_rooms::<RoomUsecaseImpl<RoomRepoImpl>>),
        )
        .route(
            "/",
            get(read_content_rooms::<RoomUsecaseImpl<RoomRepoImpl>>),
        );

    Router::new()
        .merge(room_router)
        .nest("/{room_id}/content", content_router)
        .nest("/answer", answer_router)
        .layer(Extension(Arc::new(usecase)))
}
