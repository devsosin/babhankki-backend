use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Notification {
    id: Option<i64>,
    noti_type: String,
    content: String,
    link: String,
    image_key: String,
    user_id: i64,
    read_at: Option<NaiveDateTime>,
    created_at: Option<NaiveDateTime>,
}

impl Notification {
    pub fn new(
        noti_type: String,
        content: String,
        link: String,
        image_key: String,
        user_id: i64,
    ) -> Self {
        Self {
            id: None,
            noti_type,
            content,
            link,
            image_key,
            user_id,
            read_at: None,
            created_at: None,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_noti_type(&self) -> &str {
        &self.noti_type
    }

    pub fn get_content(&self) -> &str {
        &self.content
    }

    pub fn get_link(&self) -> &str {
        &self.link
    }

    pub fn get_image_key(&self) -> &str {
        &self.image_key
    }
}
