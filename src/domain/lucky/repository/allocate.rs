use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::global::errors::CustomError;

pub async fn save_today_lucky(pool: &PgPool) -> Result<Vec<i64>, Arc<CustomError>> {
    let result = sqlx::query(
        "
        WITH GetMatching AS (
            SELECT id 
            FROM tb_matching 
            WHERE target_dt = CURRENT_DATE
        ),
        GetUser AS (
            SELECT user_id 
            FROM tb_group 
            WHERE matching_id IN (SELECT id FROM GetMatching)
        )
        INSERT INTO tb_user_lucky (user_id, lucky_id)
        SELECT u.user_id,
            (
                SELECT l.id 
                FROM tb_lucky l 
                WHERE l.is_active = true 
                AND l.id > (u.user_id * 0) -- 유저 값을 참조하여 상관관계 강제 (dummy condition)
                ORDER BY random() 
                LIMIT 1
            )
        FROM GetUser u
        RETURNING id;
    ",
    )
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveTodayLucky): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("TodayLucky".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let ids = result.get("id");
    Ok(ids)
}
