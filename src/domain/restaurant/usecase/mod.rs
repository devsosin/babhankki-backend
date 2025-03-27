use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{
    dto::request::{EditRestaurant, NewRestaurant},
    entity::Restaurant,
    repository::RestaurantRepository,
};

pub struct RestaurantUsecaseImpl<T>
where
    T: RestaurantRepository,
{
    repository: T,
}

impl<T> RestaurantUsecaseImpl<T>
where
    T: RestaurantRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait RestaurantUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_restaurant(
        &self,
        new_restaurant: &NewRestaurant,
    ) -> Result<i32, Arc<CustomError>>;
    async fn read_restaurants(&self) -> Result<Vec<Restaurant>, Arc<CustomError>>;
    async fn delete_restaurant(&self, restaurant_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_restaurant(
        &self,
        restaurant_id: i32,
        edit_restaurant: EditRestaurant,
    ) -> Result<(), Arc<CustomError>>;
}

impl<T> RestaurantUsecase for RestaurantUsecaseImpl<T>
where
    T: RestaurantRepository,
{
    async fn create_restaurant(
        &self,
        new_restaurant: &NewRestaurant,
    ) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_restaurant(new_restaurant.to_entity())
            .await
    }

    async fn read_restaurants(&self) -> Result<Vec<Restaurant>, Arc<CustomError>> {
        self.repository.get_restaurants().await
    }

    async fn delete_restaurant(&self, restaurant_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_restaurant(restaurant_id).await
    }

    async fn update_restaurant(
        &self,
        restaurant_id: i32,
        edit_restaurant: EditRestaurant,
    ) -> Result<(), Arc<CustomError>> {
        let restaurant_update = edit_restaurant.to_entity(restaurant_id);
        self.repository.update_restaurant(restaurant_update).await
    }
}
