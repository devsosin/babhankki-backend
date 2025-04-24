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
            SELECT id, target_dt
            FROM tb_matching
            WHERE id = $2
        ),
        UserScheduleCheck AS (
            SELECT COUNT(*) AS cnt
            FROM tb_group g
                LEFT JOIN tb_matching m ON m.id = g.matching_id
            WHERE g.user_id = $1 
                AND m.target_dt = (SELECT target_dt FROM MatchingExists)
        ),
        GroupGenderCheck AS (
            SELECT COUNT(*) AS cnt
            FROM MatchingExists m 
                JOIN tb_group g ON m.id = g.matching_id
                JOIN tb_user u ON u.id = g.user_id
            WHERE u.gender = (SELECT gender FROM tb_user WHERE id = $1)
        )
        INSERT INTO tb_group (user_id, matching_id) 
            SELECT $1, $2
            FROM UserScheduleCheck
            WHERE cnt = 0 AND 3 > (SELECT cnt FROM GroupGenderCheck)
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
