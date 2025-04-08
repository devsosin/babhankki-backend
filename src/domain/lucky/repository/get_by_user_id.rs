use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::lucky::entity::Lucky, global::errors::CustomError};

pub async fn get_today_lucky(pool: &PgPool, user_id: i64) -> Result<Lucky, Arc<CustomError>> {
    let lucky = sqlx::query_as::<_, Lucky>(
        "
        WITH TodayLucky AS (
            SELECT lucky_id
            FROM tb_user_lucky
            WHERE user_id = $1
            ORDER BY -id
            LIMIT 1
        )
        SELECT * FROM tb_lucky WHERE lucky_id = (SELECT lucky_id FROM TodayLucky)",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetLuckys): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("TodayLucky".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(lucky)
}
