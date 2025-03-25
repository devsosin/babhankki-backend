use serde::{Deserialize, Serialize};

use crate::domain::restaurant::entity::Restaurant;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewRestaurant {
    name: String,
    map_key: String,
    city: String,
    region: String,
}

impl NewRestaurant {
    pub fn new(name: String, map_key: String, city: String, region: String) -> Self {
        Self {
            name,
            map_key,
            city,
            region,
        }
    }

    pub fn to_entity(&self) -> Restaurant {
        Restaurant::new(
            self.name.clone(),
            self.map_key.clone(),
            self.city.clone(),
            self.region.clone(),
        )
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
