use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::DeleteResult, errors::CustomError};

pub async fn delete_message(
    pool: &PgPool,
    message_id: i64,
    user_id: i64,
) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, DeleteResult>(
        r"
        WITH DeleteMessage AS (
            DELETE FROM tb_message
            WHERE id = $1 AND user_id = $2
            RETURNING id
        )
        SELECT 
            true AS is_exist,
            true AS is_authorized,
            (SELECT COUNT(*) FROM DeleteMessage) AS delete_count
        ",
    )
    .bind(message_id)
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(DeleteMessage {}): {:?}", message_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if result.get_count() == 0 {
        return Err(Arc::new(CustomError::Unauthorized(
            "MessageRole".to_string(),
        )));
    }

    Ok(())
}
