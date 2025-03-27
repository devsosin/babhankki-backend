use serde::{Deserialize, Serialize};

use crate::domain::lucky::entity::Lucky;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewLucky {
    is_taro: bool,
    content: String,
}

impl NewLucky {
    pub fn new(is_taro: bool, content: String) -> Self {
        Self { is_taro, content }
    }

    pub fn to_entity(&self) -> Lucky {
        Lucky::new(self.is_taro, self.content.clone(), true)
    }

    pub fn get_content(&self) -> &str {
        &self.content
    }
}
