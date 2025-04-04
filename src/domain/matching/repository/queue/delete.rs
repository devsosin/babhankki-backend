use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::DeleteResult, errors::CustomError};

pub async fn delete_queue(
    pool: &PgPool,
    user_id: i64,
    queue_id: i64,
) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, DeleteResult>(
        r"
        WITH QueueExists AS (
            SELECT id, user_id
            FROM tb_matching_queue
            WHERE id = $2
        ),
        AuthorityCheck AS (
            SELECT id, user_id
            FROM QueueExists
            WHERE user_id = $1
        ),
        DeleteMatchingQueue AS (
            DELETE FROM tb_matching_queue
            WHERE id = $2
                AND EXISTS (SELECT id FROM AuthorityCheck) = true
            RETURNING id
        ),
        SELECT 
            EXISTS (SELECT 1 FROM QueueExists) AS is_exist,
            EXISTS (SELECT 1 FROM AuthorityCheck) AS is_authorized,
            (SELECT COUNT(*) FROM DeleteMatchingQueue) AS delete_count
        ",
    )
    .bind(user_id)
    .bind(queue_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(DeleteMatchingQueue {}): {:?}", queue_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("MatchingQueue".to_string())));
    } else if !result.get_authorized() {
        return Err(Arc::new(CustomError::Unauthorized(
            "MatchingQueueUser".to_string(),
        )));
    }

    Ok(())
}
