use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::content::entity::Content, global::errors::CustomError};

pub async fn get_contents(pool: &PgPool) -> Result<Vec<Content>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, Content>("SELECT * FROM tb_content")
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetContents): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("Content".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
