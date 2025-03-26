use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::lucky::entity::Lucky, global::errors::CustomError};

pub async fn save_lucky(pool: &PgPool, lucky: Lucky) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_lucky (is_taro, content) 
            VALUES ($1, $2)
            RETURNING id;
    ",
    )
    .bind(lucky.is_taro())
    .bind(lucky.get_content())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveLucky): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("Lucky".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
