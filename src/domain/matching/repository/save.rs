use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::matching::entity::Matching, global::errors::CustomError};

pub async fn save_matching(pool: &PgPool, matching: Matching) -> Result<i32, Arc<CustomError>> {
    // 여러 개 한번에 추가..

    let result = sqlx::query(
        "INSERT INTO tb_matching (title, status, target_dt) 
            VALUES ($1, 'wait', $3)
            ON CONFLICT (file_key) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(matching.get_title())
    .bind(matching.get_target_dt())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveMatching): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("Matching".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
