use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::UpdateResult, errors::CustomError};

pub async fn update_group(
    pool: &PgPool,
    user_id: i64,
    matching_id: i32,
) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, UpdateResult>(
        r"
        WITH GroupExists AS (
            SELECT id, participated_at
            FROM tb_matching_group
            WHERE matching_id = $2 AND user_id = $1 
                AND participated_at IS NOT NULL
        ),
        UpdateGroup AS (
            UPDATE tb_group SET participated_at = NOW()
            WHERE id = (SELECT id FROM GroupExists)
            RETURNING id
        )
        SELECT 
            EXISTS (SELECT 1 FROM GroupExists) AS is_exist,
            true AS is_authorized,
            false AS is_duplicated,
            (SELECT COUNT(*) FROM UpdateGroup) AS update_count;
    ",
    )
    .bind(user_id)
    .bind(matching_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(UpdateGroup {}): {:?}", matching_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("Group".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("Group".to_string())));
    }

    Ok(())
}
