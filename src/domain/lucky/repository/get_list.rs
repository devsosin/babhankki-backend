use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::lucky::entity::Lucky, global::errors::CustomError};

pub async fn get_luckys(pool: &PgPool) -> Result<Vec<Lucky>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, Lucky>("SELECT * FROM tb_lucky")
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetLuckys): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("Lucky".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
