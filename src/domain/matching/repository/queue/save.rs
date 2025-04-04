use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::matching::entity::MatchingQueue, global::errors::CustomError};

pub async fn save_queue(pool: &PgPool, queue: MatchingQueue) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_matching_queue (user_id, target_dt) 
            VALUES ($1, $2)
            ON CONFLICT (file_key) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(queue.get_user_id())
    .bind(queue.get_target_dt())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveMatchinQueue): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("MatchinQueue".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
