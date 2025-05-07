use std::{str::FromStr, sync::Arc};

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::global::{
    api::fcm::{NotificationData, PushData},
    errors::CustomError,
};

use super::constants::notification::NotificationType;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Notification {
    id: Option<i64>,
    noti_type: String,
    title: String,
    content: String,
    link: String,
    image_key: String,
    user_id: Option<i64>,
    read_at: Option<NaiveDateTime>,
    created_at: Option<NaiveDateTime>,
}

impl Notification {
    pub fn new(
        noti_type: String,
        title: String,
        content: String,
        link: String,
        image_key: String,
    ) -> Self {
        Self {
            id: None,
            noti_type,
            title,
            content,
            link,
            image_key,
            user_id: None,
            read_at: None,
            created_at: None,
        }
    }

    pub fn get_user_id(&self) -> &Option<i64> {
        &self.user_id
    }

    pub fn get_noti_type(&self) -> &str {
        &self.noti_type
    }

    pub fn get_title(&self) -> &str {
        &self.title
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

    pub fn id(&mut self, id: i64) -> &mut Self {
        self.id = Some(id);
        self
    }

    pub fn to_noti_data(&self) -> Result<NotificationData, Arc<CustomError>> {
        let notification_type = NotificationType::from_str(self.get_noti_type())?;

        Ok(NotificationData::new(
            notification_type.get_title(),
            notification_type.get_content(),
        ))
    }

    pub fn to_push_data(&self, id: i64) -> Result<PushData, Arc<CustomError>> {
        let notification_type = NotificationType::from_str(self.get_noti_type())?;

        Ok(PushData::new(notification_type.get_link(), id.to_string()))
    }
}
