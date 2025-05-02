use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::notification::entity::Notification;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewNotification {
    #[validate(length(min = 2))]
    noti_type: String,
    #[validate(length(min = 8))]
    content: String,

    // 여기 확인 필요 - app_url
    #[validate(url)]
    link: String,
    #[validate(length(min = 4))]
    image_key: String,
}

enum NotificationType {
    CONTENT,
    GUIDE,
    OPEN,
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

#[derive(Debug, Deserialize, PartialEq, Clone, Validate)]
pub struct SearchParam {
    #[validate(range(min = 1))]
    page: Option<i32>,
    #[validate(range(min = 1, max = 100))]
    size: Option<i32>,
}

impl SearchParam {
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
