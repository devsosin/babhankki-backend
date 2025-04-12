use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::global::errors::CustomError;

const MAX_MEMBER: usize = 6;

pub async fn save_group(
    pool: &PgPool,
    user_id: i64,
    matching_id: i32,
) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query(
        "
        WITH MatchingExists AS (
            SELECT m.target_dt, COUNT(*) AS cnt
            FROM tb_matching m
                JOIN tb_group g ON g.matching_id=m.id
            WHERE m.id = $2
            GROUP BY m.id
        ),
        UserScheduleCheck AS (
            SELECT COUNT(*) AS cnt -- 0 이어야함
            FROM tb_group g
                JOIN tb_matching m ON m.id = g.matching_id
            WHERE g.user_id = $1 
                AND m.target_dt = (SELECT target_dt FROM MatchingExists)
        )
        INSERT INTO tb_group (user_id, matching_id) 
            SELECT $1, $2
            FROM UserScheduleCheck
            WHERE cnt = 0 AND 6 > (SELECT cnt FROM MatchingExists)
            RETURNING id;
    ",
    )
    .bind(user_id)
    .bind(matching_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveMatchingGroup): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => {
                CustomError::ValidationError("MaxMatchingGroup".to_string())
            }
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
