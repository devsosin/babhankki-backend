use std::sync::Arc;

use delete::delete_restaurants;
use get_list::get_restaurants;
use save::save_restaurant;
use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::Restaurant;

mod delete;
mod get_list;
mod save;

pub struct RestaurantRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait RestaurantRepository: Send + Sync {
    async fn save_restaurant(&self, restaurant: Restaurant) -> Result<i32, Arc<CustomError>>;
    async fn get_restaurants(&self) -> Result<Vec<Restaurant>, Arc<CustomError>>;
    async fn delete_restaurant(&self, restaurant_id: i32) -> Result<(), Arc<CustomError>>;
}

impl RestaurantRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl RestaurantRepository for RestaurantRepoImpl {
    async fn save_restaurant(&self, restaurant: Restaurant) -> Result<i32, Arc<CustomError>> {
        save_restaurant(&self.pool, restaurant).await
    }

    async fn get_restaurants(&self) -> Result<Vec<Restaurant>, Arc<CustomError>> {
        get_restaurants(&self.pool).await
    }

    async fn delete_restaurant(&self, restaurant_id: i32) -> Result<(), Arc<CustomError>> {
        delete_restaurants(&self.pool, restaurant_id).await
    }
}
