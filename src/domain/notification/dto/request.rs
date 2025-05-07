use std::str::FromStr;

use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::notification::{
    constants::notification::NotificationType, entity::Notification,
};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewNotification {
    #[validate(length(min = 2))]
    noti_type: String,
    #[validate(length(min = 4))]
    image_key: String,
}

impl NewNotification {
    pub fn new(noti_type: String, image_key: String) -> Self {
        Self {
            noti_type,
            image_key,
        }
    }

    pub fn to_entity(&self) -> Notification {
        let notification_type = NotificationType::from_str(&self.noti_type).unwrap();

        Notification::new(
            self.noti_type.to_string(),
            notification_type.get_title(),
            notification_type.get_content(),
            notification_type.get_link(),
            self.image_key.to_string(),
        )
    }

    pub fn get_noti_type(&self) -> &str {
        &self.noti_type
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
