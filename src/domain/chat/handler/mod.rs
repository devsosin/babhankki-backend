use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post},
};
use sqlx::PgPool;

mod message {
    pub mod create;
    pub mod delete;
    pub mod read;
}

mod create;
mod read;

use create::create_chatrooms;
use message::{create::create_message, delete::delete_message, read::read_messages};
use read::read_chatrooms;

use super::{repository::ChatRepoImpl, usecase::ChatUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = ChatRepoImpl::new(pool.clone());
    let usecase = ChatUsecaseImpl::new(repository);

    let message_router = Router::new()
        .route("/", post(create_message::<ChatUsecaseImpl<ChatRepoImpl>>))
        .route("/", get(read_messages::<ChatUsecaseImpl<ChatRepoImpl>>))
        .route(
            "/{message_id}",
            delete(delete_message::<ChatUsecaseImpl<ChatRepoImpl>>),
        );

    let chat_router = Router::new()
        .route("/", post(create_chatrooms::<ChatUsecaseImpl<ChatRepoImpl>>))
        .route("/", get(read_chatrooms::<ChatUsecaseImpl<ChatRepoImpl>>));

    Router::new()
        .merge(chat_router)
        .nest("/{chatroom_id}", message_router)
        .layer(Extension(Arc::new(usecase)))
}
