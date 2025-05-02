use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::restaurant::entity::{Restaurant, RestaurantUpdate};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewRestaurant {
    #[validate(length(min = 2))]
    name: String,
    #[validate(length(min = 2))]
    map_key: String,
    #[validate(length(min = 5))]
    image_key: String,
    #[validate(length(min = 1))]
    city: String,
    #[validate(length(min = 1))]
    region: String,
}

impl NewRestaurant {
    pub fn to_entity(&self) -> Restaurant {
        Restaurant::new(
            self.name.clone(),
            self.map_key.clone(),
            self.image_key.clone(),
            self.city.clone(),
            self.region.clone(),
        )
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq, Serialize)]
pub struct EditRestaurant {
    name: String,
    map_key: String,
    image_key: String,
    city: String,
    region: String,
}

impl EditRestaurant {
    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn to_entity(&self, restaurant_id: i32) -> RestaurantUpdate {
        RestaurantUpdate::new(
            restaurant_id,
            self.name.clone(),
            self.map_key.clone(),
            self.image_key.clone(),
            self.city.clone(),
            self.region.clone(),
        )
    }
}
