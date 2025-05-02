use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::interest::entity::Category;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewCategory {
    #[validate(length(min = 2))]
    name: String,
}

impl NewCategory {
    pub fn to_entity(&self) -> Category {
        Category::new(self.name.to_string())
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
