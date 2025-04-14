use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Banner {
    id: Option<i32>,
    image_key: String,
    is_active: bool,
    created_at: Option<NaiveDateTime>,
}

impl Banner {
    pub fn new(image_key: String) -> Self {
        Self {
            id: None,
            image_key,
            is_active: true,
            created_at: None,
        }
    }

    pub fn get_image_key(&self) -> &str {
        &self.image_key
    }

    pub fn is_active(&self) -> &bool {
        &self.is_active
    }
}
