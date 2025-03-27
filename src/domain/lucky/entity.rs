use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Lucky {
    id: Option<i32>,
    is_taro: bool,
    content: String,
    is_active: bool,
}

impl Lucky {
    pub fn new(is_taro: bool, content: String, is_active: bool) -> Self {
        Self {
            id: None,
            is_taro,
            content,
            is_active,
        }
    }

    pub fn is_taro(&self) -> &bool {
        &self.is_taro
    }
    pub fn get_content(&self) -> &str {
        &self.content
    }
}
