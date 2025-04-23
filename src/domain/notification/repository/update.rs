use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::UpdateResult, errors::CustomError};

pub async fn update_notification(
    pool: &PgPool,
    user_id: i64,
    notification_id: i64,
) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, UpdateResult>(
        r"
        WITH NotificationExists AS (
            SELECT id, user_id
            FROM tb_notification
            WHERE id = $2
        ),
        AuthorityCheck AS (
            SELECT id, user_id
            FROM NotificationExists
            WHERE user_id = $1
        ),
        UpdateBook AS (
            UPDATE tb_notification SET read_at = NOW()
            WHERE id = $2 
                AND EXISTS (SELECT id FROM AuthorityCheck) = true
            RETURNING id
        )
        SELECT 
            EXISTS (SELECT 1 FROM NotificationExists) AS is_exist,
            EXISTS (SELECT 1 FROM AuthorityCheck) AS is_authorized,
            false AS is_duplicated,
            (SELECT COUNT(*) FROM UpdateBook) AS update_count;
    ",
    )
    .bind(user_id)
    .bind(notification_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(UpdateNotification {}): {:?}", notification_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("Notification".to_string())));
    } else if !result.get_authorized() {
        return Err(Arc::new(CustomError::Unauthorized(
            "NotificationUser".to_string(),
        )));
    } else if result.get_duplicated() {
        return Err(Arc::new(CustomError::Duplicated(
            "Notification".to_string(),
        )));
    }

    Ok(())
}
