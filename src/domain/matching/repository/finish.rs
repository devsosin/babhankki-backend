use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::matching::constants::status::MatchingStatus, global::errors::CustomError};

const TARGET_STATUS: MatchingStatus = MatchingStatus::OPEN;
const FINISH_STATUS: MatchingStatus = MatchingStatus::FINISH;

pub async fn finish_matching(pool: &PgPool) -> Result<(), Arc<CustomError>> {
    sqlx::query(
        r"
        UPDATE tb_matching SET status = $2
        WHERE target_dt >= CURRENT_DATE, status = $1
        RETURNING id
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

    Ok(())
}
