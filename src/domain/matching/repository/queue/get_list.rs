use std::sync::Arc;

use chrono::NaiveDate;
use sqlx::PgPool;

use crate::{domain::matching::repository::entity::QueueMemberResult, global::errors::CustomError};

pub async fn get_queues(
    pool: &PgPool,
    target_dt: NaiveDate,
) -> Result<Vec<QueueMemberResult>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, QueueMemberResult>(
        "
        SELECT q.id as queue_id, q.target_dt as target_dt, 
            u.id as user_id, u.nickname as u.nickname, p.image_key as image_key
        FROM tb_matching_queue q
            JOIN tb_user u ON u.id = q.user_id
            JOIN tb_profile p ON p.user_id = u.id
        WHERE target_dt=$1
        ",
    )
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
