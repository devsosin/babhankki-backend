use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Lucky {
    id: Option<i32>,
    is_taro: bool,
    content: String,
}

impl Lucky {
    pub fn new(is_taro: bool, content: String) -> Self {
        Self {
            id: None,
            is_taro,
            content,
        }
    }

    pub fn is_taro(&self) -> &bool {
        &self.is_taro
    }
    pub fn get_content(&self) -> &str {
        &self.content
    }
}
