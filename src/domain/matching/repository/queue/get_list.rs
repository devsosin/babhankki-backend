use std::sync::Arc;

use chrono::NaiveDate;
use sqlx::PgPool;

use crate::{domain::matching::entity::MatchingQueue, global::errors::CustomError};

pub async fn get_queues(
    pool: &PgPool,
    target_dt: NaiveDate,
) -> Result<Vec<MatchingQueue>, Arc<CustomError>> {
    let rows =
        sqlx::query_as::<_, MatchingQueue>("SELECT * FROM tb_matching_queue WHERE target_dt=$1")
            .bind(target_dt)
            .fetch_all(pool)
            .await
            .map_err(|e| {
                let err_msg = format!("Error(GetMatchingQueue): {:?}", &e);
                tracing::error!("{}", err_msg);

                let err = match e {
                    sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                    sqlx::Error::RowNotFound => CustomError::NotFound("MatchingQueue".to_string()),
                    _ => CustomError::Unexpected(e.into()),
                };

                Arc::new(err)
            })?;

    Ok(rows)
}
