use std::sync::Arc;

use sqlx::{Executor, Postgres, Row, Transaction};

use crate::global::errors::CustomError;

const MAX_MEMBER: i32 = 6;

pub async fn save_group(
    transaction: &mut Transaction<'_, Postgres>,
    user_id: i64,
    matching_id: i32,
) -> Result<i64, Arc<CustomError>> {
    // 성별 비율 체크 로직
    // GroupGenderCheck AS (
    //     SELECT COUNT(*) AS cnt
    //     FROM MatchingExists m
    //         JOIN tb_group g ON m.id = g.matching_id
    //         JOIN tb_user u ON u.id = g.user_id
    //     WHERE u.gender = (SELECT gender FROM tb_user WHERE id = $1)
    // )
    let query = sqlx::query(
        "
        WITH MatchingAuthorityCheck AS (
            SELECT m.id, m.target_dt, COUNT(*) AS cnt
            FROM tb_matching m
                LEFT JOIN tb_group g ON m.id = g.matching_id
                            -- 시작이전까지만 신청가능
            WHERE m.id = $2 AND m.target_dt >= CURRENT_DATE
            GROUP BY m.id
            HAVING COUNT(*) < $3
        ),
        UserScheduleCheck AS (
            SELECT COUNT(*) AS cnt
            FROM tb_group g
                LEFT JOIN tb_matching m ON m.id = g.matching_id
            WHERE g.user_id = $1 
                AND m.target_dt = (SELECT target_dt FROM MatchingAuthorityCheck)
        )
        INSERT INTO tb_group (user_id, matching_id) 
            SELECT $1, $2
            FROM UserScheduleCheck
            WHERE cnt = 0 AND EXISTS (SELECT 1 FROM MatchingAuthorityCheck)
            RETURNING id;
    ",
    )
    .bind(user_id)
    .bind(matching_id)
    .bind(MAX_MEMBER);

    let result = transaction.fetch_one(query).await.map_err(|e| {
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
