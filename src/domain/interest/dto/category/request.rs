use serde::{Deserialize, Serialize};

use crate::domain::interest::entity::Category;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewCategory {
    name: String,
}

impl NewCategory {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn to_entity(&self) -> Category {
        Category::new(self.name.to_string())
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
