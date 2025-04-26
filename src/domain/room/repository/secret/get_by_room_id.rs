use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::room::repository::entity::SecretResult, global::errors::CustomError};

pub async fn get_secret(
    pool: &PgPool,
    user_id: i64,
    room_id: i32,
) -> Result<SecretResult, Arc<CustomError>> {
    let row = sqlx::query_as::<_, SecretResult>(
        "
        WITH AuthorityCheck AS (
            SELECT 1
            FROM tb_room r
                JOIN tb_matching m ON m.id = r.matching_id
                JOIN tb_group g ON m.id = g.matching_id
            WHERE r.id = $2 AND g.user_id = $1
        )
        SELECT s.id, c.id AS content_id, c.content_type, c.question
        FROM tb_secret s
            JOIN tb_content c ON c.id = s.content_id
        WHERE s.room_id = $2 AND EXISTS (SELECT 1 FROM AuthorityCheck)",
    )
    .bind(user_id)
    .bind(room_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetSecret): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("Secret".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(row)
}
