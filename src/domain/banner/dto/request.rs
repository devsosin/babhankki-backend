use serde::{Deserialize, Serialize};

use crate::domain::banner::entity::Banner;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewBanner {
    image_key: String,
}

impl NewBanner {
    pub fn new(image_key: String) -> Self {
        Self { image_key }
    }

    pub fn to_entity(&self) -> Banner {
        Banner::new(self.image_key.clone())
    }

    pub fn get_image_key(&self) -> &str {
        &self.image_key
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct SearchParam {
    is_active: Option<bool>,
}

impl SearchParam {
    pub fn get_is_active(&self) -> Option<bool> {
        self.is_active
    }
}
