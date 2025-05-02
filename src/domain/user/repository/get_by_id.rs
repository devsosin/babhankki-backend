use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::user::entity::User, global::errors::CustomError};

pub async fn get_by_id(pool: &PgPool, id: i64) -> Result<User, Arc<CustomError>> {
    let row = sqlx::query_as::<_, User>("SELECT * FROM tb_user WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetUser {}): {:?}", id, &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("User".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(row)
}
