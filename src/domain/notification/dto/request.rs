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
