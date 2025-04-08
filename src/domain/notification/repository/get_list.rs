use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::notification::entity::Notification, global::errors::CustomError};

pub async fn get_notifications(
    pool: &PgPool,
    user_id: i64,
    page: i32,
    size: i32,
) -> Result<Vec<Notification>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, Notification>(
        "
        SELECT * FROM tb_notification WHERE user_id=$1
        LIMIT $2
        OFFSET $3
    ",
    )
    .bind(user_id)
    .bind(size)
    .bind((page - 1) * size)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetNotifications): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("Notification".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
