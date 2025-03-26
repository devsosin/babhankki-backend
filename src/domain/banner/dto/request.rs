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
