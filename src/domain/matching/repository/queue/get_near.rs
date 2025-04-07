use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::matching::entity::MatchingQueue, global::errors::CustomError};

pub async fn get_near_queue(
    pool: &PgPool,
    user_id: i64,
) -> Result<MatchingQueue, Arc<CustomError>> {
    let queue = sqlx::query_as::<_, MatchingQueue>(
        "SELECT *
        FROM tb_matching_queue
        WHERE user_id = $1 AND target_dt >= CURRENT_DATE
        ",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetNearQueue {}): {:?}", user_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("NearQueue".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(queue)
}
