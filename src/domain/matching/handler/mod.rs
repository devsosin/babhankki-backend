use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use create::create_matching;
use group::{
    create::create_groups, delete::delete_group, read::read_group_members, update::update_group,
};
use read::{read_matching, read_matchings, read_near_matching};
use sqlx::PgPool;

mod queue {
    pub mod create;
    pub mod delete;
    pub mod read;
}

mod group {
    pub mod create;
    pub mod delete;
    pub mod read;
    pub mod update;
}

mod create;
mod read;

use queue::{create::create_queue, delete::delete_queue, read::read_queues};

use super::{repository::MatchingRepoImpl, usecase::MatchingUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = MatchingRepoImpl::new(pool.clone());
    let usecase = MatchingUsecaseImpl::new(repository);

    let queue_router = Router::new()
        .route(
            "/",
            post(create_queue::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        )
        .route(
            "/",
            get(read_queues::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        )
        .route(
            "/{queue_id}",
            delete(delete_queue::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        );

    let matching_router = Router::new()
        .route(
            "/",
            post(create_matching::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        )
        .route(
            "/",
            get(read_matchings::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        )
        .route(
            "/{matching_id}",
            get(read_matching::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        )
        .route(
            "/near",
            get(read_near_matching::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        );

    let group_router = Router::new()
        .route(
            "/{matching_id}",
            post(create_groups::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        )
        .route(
            "/{matching_id}",
            delete(delete_group::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        )
        .route(
            "/{matching_id}",
            put(update_group::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        )
        .route(
            "/{matching_id}",
            get(read_group_members::<MatchingUsecaseImpl<MatchingRepoImpl>>),
        );

    Router::new()
        .merge(matching_router)
        .nest("/queue", queue_router)
        .nest("/group", group_router)
        .layer(Extension(Arc::new(usecase)))
}
