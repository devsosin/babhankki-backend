use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::notification::entity::Notification, global::errors::CustomError};

pub async fn save_notification(
    pool: &PgPool,
    notification: Notification,
) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_notification (user_id, noti_type, content, link, image_key) 
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (file_key) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(notification.get_user_id())
    .bind(notification.get_noti_type())
    .bind(notification.get_content())
    .bind(notification.get_link())
    .bind(notification.get_image_key())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveNotification): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("Notification".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
