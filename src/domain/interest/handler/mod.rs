use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use category::{create::create_category, delete::delete_category, read::read_categories};
use create::create_interest;
use delete::delete_interest;
use read::read_interests;
use sqlx::PgPool;
use update::update_interest;
use user::{create::create_user_interests, read::read_user_interests};

mod category {
    pub mod create;
    pub mod delete;
    pub mod read;
}

mod user {
    pub mod create;
    pub mod read;
}

mod create;
mod delete;
mod read;
mod update;

use super::{repository::InterestRepoImpl, usecase::InterestUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
    let repository = InterestRepoImpl::new(pool.clone());
    let usecase = InterestUsecaseImpl::new(repository);

    let category_router = Router::new()
        .route(
            "/",
            post(create_category::<InterestUsecaseImpl<InterestRepoImpl>>),
        )
        .route(
            "/",
            get(read_categories::<InterestUsecaseImpl<InterestRepoImpl>>),
        )
        .route(
            "/{category_id}",
            delete(delete_category::<InterestUsecaseImpl<InterestRepoImpl>>),
        );

    let user_router = Router::new()
        .route(
            "/",
            post(create_user_interests::<InterestUsecaseImpl<InterestRepoImpl>>),
        )
        .route(
            "/",
            get(read_user_interests::<InterestUsecaseImpl<InterestRepoImpl>>),
        );

    let interest_router = Router::new()
        .route(
            // 실제로는 카테고리 id임
            "/{interest_id}",
            post(create_interest::<InterestUsecaseImpl<InterestRepoImpl>>),
        )
        .route(
            "/{interest_id}",
            delete(delete_interest::<InterestUsecaseImpl<InterestRepoImpl>>),
        )
        .route(
            "/{interest_id}",
            put(update_interest::<InterestUsecaseImpl<InterestRepoImpl>>),
        )
        .route(
            "/",
            get(read_interests::<InterestUsecaseImpl<InterestRepoImpl>>),
        );

    Router::new()
        .merge(interest_router)
        .nest("/user", user_router)
        .nest("/category", category_router)
        .layer(Extension(Arc::new(usecase)))
}
