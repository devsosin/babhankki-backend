use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::matching::constants::status::MatchingStatus, global::errors::CustomError};

const TARGET_STATUS: MatchingStatus = MatchingStatus::OPEN;
const FINISH_STATUS: MatchingStatus = MatchingStatus::FINISH;

pub async fn finish_matching(pool: &PgPool) -> Result<Vec<i64>, Arc<CustomError>> {
    let result = sqlx::query(
        r"
        WITH FinishMatchings AS (
            UPDATE tb_matching SET status = $2
            -- 하루 전날 ~
            WHERE target_dt >= (CURRENT_DATE - 1) AND status = $1
            RETURNING id
        )
        SELECT g.user_id
        FROM FinishMatchings f
            JOIN tb_group g ON f.id = g.matching_id
        ",
    )
    .bind(TARGET_STATUS.to_string())
    .bind(FINISH_STATUS.to_string())
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(FinishMatching): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("FinishMatching".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let ids = result.iter().map(|r| r.get("user_id")).collect();
    Ok(ids)
}
