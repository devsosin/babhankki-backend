use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use sqlx::PgPool;

mod create;
mod delete;
mod read;
mod update;

use create::create_restaurant;
use delete::delete_restaurant;
use read::read_restaurants;
use update::update_restaurant;

use super::{repository::RestaurantRepoImpl, usecase::RestaurantUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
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
