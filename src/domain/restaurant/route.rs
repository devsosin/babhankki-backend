use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{
        create::create_restaurant, delete::delete_restaurant, read::read_restaurants,
        update::update_restaurant,
    },
    repository::RestaurantRepoImpl,
    usecase::RestaurantUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
    let repository = RestaurantRepoImpl::new(pool.clone());
    let usecase = RestaurantUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            post(create_restaurant::<RestaurantUsecaseImpl<RestaurantRepoImpl>>),
        )
        .route(
            "/",
            get(read_restaurants::<RestaurantUsecaseImpl<RestaurantRepoImpl>>),
        )
        .route(
            "/{restaurant_id}",
            delete(delete_restaurant::<RestaurantUsecaseImpl<RestaurantRepoImpl>>),
        )
        .route(
            "/{restaurant_id}",
            put(update_restaurant::<RestaurantUsecaseImpl<RestaurantRepoImpl>>),
        )
        .layer(Extension(Arc::new(usecase)))
}
