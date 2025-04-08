use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::matching::entity::MatchingQueue, global::errors::CustomError};

pub async fn get_queues_by_user(
    pool: &PgPool,
    user_id: i64,
    month: i32,
) -> Result<Vec<MatchingQueue>, Arc<CustomError>> {
    // 나중에 매칭 안된 대기열도 처리해야할 수 있음
    let queue = sqlx::query_as::<_, MatchingQueue>(
        "SELECT *
        FROM tb_matching_queue
        WHERE user_id = $1 AND to_char(target_dt, 'MM') = $2
        ",
    )
    .bind(user_id)
    .bind(month)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetQueues {}): {:?}", user_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("Queues".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(queue)
}
