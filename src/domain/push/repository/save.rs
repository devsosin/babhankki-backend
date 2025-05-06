use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::push::entity::PushToken, global::errors::CustomError};

pub async fn save_push_token(
    pool: &PgPool,
    push_token: PushToken,
) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_push_token (user_id, device_id, token) 
            VALUES ($1, $2, $3)
            ON CONFLICT (device_id) DO UPDATE SET token = $3
            RETURNING id;
    ",
    )
    .bind(push_token.get_user_id())
    .bind(push_token.get_device_id())
    .bind(push_token.get_token())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SavePushToken): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("PushToken".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
