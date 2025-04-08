use serde::{Deserialize, Serialize};

use crate::domain::notification::entity::Notification;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewNotification {
    noti_type: String,
    content: String,
    link: String,
    image_key: String,
}

impl NewNotification {
    pub fn new(noti_type: String, content: String, link: String, image_key: String) -> Self {
        Self {
            noti_type,
            content,
            link,
            image_key,
        }
    }

    pub fn to_entity(&self, user_id: i64) -> Notification {
        Notification::new(
            self.noti_type.to_string(),
            self.content.to_string(),
            self.link.to_string(),
            self.image_key.to_string(),
            user_id,
        )
    }

    pub fn get_content(&self) -> &str {
        &self.content
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct SearchParam {
    page: Option<i32>,
    size: Option<i32>,
}

impl SearchParam {
    pub fn is_valid(&self) -> bool {
        if let Some(size) = self.size {
            return 0 < size && size < 100;
        }

        true
    }

    pub fn get_page(&self) -> i32 {
        if let Some(page) = self.page {
            return page;
        }

        1
    }
    pub fn get_size(&self) -> i32 {
        if let Some(size) = self.size {
            return size;
        }

        20
    }
}
