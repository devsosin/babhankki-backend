use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::DeleteResult, errors::CustomError};

pub async fn delete_group(
    pool: &PgPool,
    user_id: i64,
    matching_id: i32,
) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, DeleteResult>(
        r"
        WITH GroupExists AS (
            SELECT g.id, g.user_id
            FROM tb_group g
                JOIN tb_matching m ON m.id = g.matching_id AND m.id = $2
                -- 해당일까지만 취소가능
            WHERE m.target_dt <= CURRENT_DATE
        ),
        AuthorityCheck AS (
            SELECT id, user_id
            FROM GroupExists
            WHERE user_id = $1
            -- 관리자 권한도 삭제 가능..
        ),
        DeleteMatchingGroup AS (
            DELETE FROM tb_group
            WHERE matching_id = $2 AND user_id = $1
                AND EXISTS (SELECT id FROM AuthorityCheck) = true
            RETURNING id
        )
        SELECT 
            EXISTS (SELECT 1 FROM GroupExists) AS is_exist,
            EXISTS (SELECT 1 FROM AuthorityCheck) AS is_authorized,
            (SELECT COUNT(*) FROM DeleteMatchingGroup) AS delete_count
        ",
    )
    .bind(user_id)
    .bind(matching_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(DeleteMatchingGroup {}): {:?}", matching_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("MatchingGroup".to_string())));
    } else if !result.get_authorized() {
        return Err(Arc::new(CustomError::Unauthorized(
            "MatchingGroupUser".to_string(),
        )));
    }

    Ok(())
}
