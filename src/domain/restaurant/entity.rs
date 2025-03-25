use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Restaurant {
    id: Option<i32>,
    name: String,
    map_key: String, // 네이버지도 or 카카오맵 key (링크용)
    city: String,
    region: String,
}

impl Restaurant {
    pub fn new(name: String, map_key: String, city: String, region: String) -> Self {
        Self {
            id: None,
            name,
            map_key,
            city,
            region,
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
    pub fn get_map_key(&self) -> &str {
        &self.map_key
    }
    pub fn get_city(&self) -> &str {
        &self.city
    }
    pub fn get_region(&self) -> &str {
        &self.region
    }
}
