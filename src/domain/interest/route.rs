use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        category::{create::create_category, delete::delete_category, read::read_categories},
        create::create_interest,
        delete::delete_interest,
        read::read_interests,
        update::update_interest,
        user::{create::create_user_interests, read::read_user_interests},
    },
    repository::InterestRepoImpl,
    usecase::InterestUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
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
