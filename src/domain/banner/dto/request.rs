use serde::{Deserialize, Serialize};

use crate::domain::banner::entity::Banner;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewBanner {
    file_key: String,
}

impl NewBanner {
    pub fn new(file_key: String) -> Self {
        Self { file_key }
    }

    pub fn to_entity(&self) -> Banner {
        Banner::new(self.file_key.clone())
    }

    pub fn get_file_key(&self) -> &str {
        &self.file_key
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
