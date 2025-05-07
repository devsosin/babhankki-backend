use reqwest::Client;
use serde_json::json;
use std::collections::HashMap;

use crate::global::errors::CustomError;

pub async fn send_push_notification(
    device_token: &str,
    notification_data: NotificationData,
    push_data: PushData,
    access_token: &str,
) -> Result<(), CustomError> {
    let client = Client::new();

    let url = format!(
        "https://fcm.googleapis.com/v1/projects/{}/messages:send",
        "babhankki"
    );

    let payload = json!({
        "message": {
            "token": device_token,
            "data": push_data.into_hashmap(),
            "notification": notification_data.into_hashmap()
        }
    });

    let res = client
        .post(&url)
        .bearer_auth(access_token)
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            tracing::error!("send push notification error: {}", e);
            CustomError::Unexpected(e.into())
        })?;

    if res.status().is_success() {
        tracing::info!("푸시알림 발송 성공");
        Ok(())
    } else {
        let err_msg = res.text().await.unwrap();
        tracing::error!("푸시알림 발송 실패 {}", &err_msg);
        Err(CustomError::Unauthorized(format!(
            "Failed to send push notification: {}",
            &err_msg
        )))
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct NotificationData {
    pub title: String,
    pub body: String,
}

impl NotificationData {
    pub fn new(title: String, body: String) -> Self {
        Self { title, body }
    }

    pub fn into_hashmap(self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("title".to_string(), self.title);
        map.insert("body".to_string(), self.body);
        map
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct PushData {
    pub link: String,
    pub notification_id: String,
}

impl PushData {
    pub fn new(link: String, notification_id: String) -> Self {
        Self {
            link,
            notification_id,
        }
    }

    pub fn into_hashmap(self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("link".to_string(), self.link);
        map.insert("notification_id".to_string(), self.notification_id);
        map
    }
}
