use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::global::errors::CustomError;

pub async fn save_user_interest(
    pool: &PgPool,
    user_id: i64,
    interest_ids: &Vec<i32>,
) -> Result<Vec<i64>, Arc<CustomError>> {
    let result = sqlx::query(
        "
        WITH DeleteOriginalInterests AS (
            DELETE FROM tb_user_interest
            WHERE user_id = $1
        )
        INSERT INTO tb_user_interest (user_id, interest_id) 
            SELECT ($1, id)
            FROM tb_interest
            WHERE id = ANY($2)
            RETURNING id;
    ",
    )
    .bind(user_id)
    .bind(interest_ids)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveUserInterests): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("UserInterests".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
