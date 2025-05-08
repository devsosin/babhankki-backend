use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::global::errors::CustomError;

pub async fn update_secret_heart(
    pool: &PgPool,
    secret_heart_id: i64,
) -> Result<i64, Arc<CustomError>> {
    let row = sqlx::query(
        r"
        UPDATE tb_secret_heart 
        SET is_send = true
        WHERE id = $1 AND is_send = false
        RETURNING target_id;
    ",
    )
    .bind(secret_heart_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(UpdateSecretHeart {}): {:?}", secret_heart_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("SecretHeart".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(row.get("target_id"))
}
