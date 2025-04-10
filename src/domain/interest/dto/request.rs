use serde::{Deserialize, Serialize};

use crate::domain::interest::entity::Interest;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewInterest {
    name: String,
}

impl NewInterest {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn to_entity(&self, category_id: i32) -> Interest {
        Interest::new(self.name.to_string(), category_id)
    }

    pub fn get_name(&self) -> &str {
        &self.name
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
