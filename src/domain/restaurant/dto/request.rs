use serde::{Deserialize, Serialize};

use crate::domain::restaurant::entity::{Restaurant, RestaurantUpdate};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewRestaurant {
    name: String,
    map_key: String,
    image_key: String,
    city: String,
    region: String,
}

impl NewRestaurant {
    pub fn new(
        name: String,
        map_key: String,
        image_key: String,
        city: String,
        region: String,
    ) -> Self {
        Self {
            name,
            map_key,
            image_key,
            city,
            region,
        }
    }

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
    pub fn new(
        name: String,
        map_key: String,
        image_key: String,
        city: String,
        region: String,
    ) -> Self {
        Self {
            name,
            map_key,
            image_key,
            city,
            region,
        }
    }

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
