use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::{domain::notification::entity::Notification, global::errors::CustomError};

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct NotificationResult {
    id: i64,
    user_id: i64,
    token: String,
}

impl NotificationResult {
    pub fn get_id(&self) -> i64 {
        self.id
    }

    pub fn get_token(&self) -> &str {
        &self.token
    }
}

pub async fn save_notification(
    pool: &PgPool,
    user_ids: Vec<i64>,
    notification: &Notification,
) -> Result<Vec<NotificationResult>, Arc<CustomError>> {
    let result = sqlx::query_as::<_, NotificationResult>(
        "
        WITH InsertNotification AS (
            INSERT INTO tb_notification (user_id, noti_type, title, content, link, image_key) 
            SELECT id, $2, $3, $4, $5, $6
            FROM tb_user
            WHERE id = ANY($1)
            RETURNING id, user_id
        )
        SELECT n.id, n.user_id, t.token 
        FROM InsertNotification n
            JOIN tb_push_token t ON n.user_id = t.user_id
    ",
    )
    .bind(&user_ids[..])
    .bind(notification.get_noti_type())
    .bind(notification.get_title())
    .bind(notification.get_content())
    .bind(notification.get_link())
    .bind(notification.get_image_key())
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveNotifications): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(result)
}
