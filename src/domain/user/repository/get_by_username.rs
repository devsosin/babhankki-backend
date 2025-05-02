use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::UserResult;

pub async fn get_by_username(
    pool: &PgPool,
    username: &str,
) -> Result<UserResult, Arc<CustomError>> {
    let row = sqlx::query_as::<_, UserResult>(
        "
        SELECT u.*, p.user_id IS NOT NULL as has_profile
        FROM tb_user u
            LEFT JOIN tb_profile p ON u.id = p.user_id
        WHERE username = $1
    ",
    )
    .bind(username)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetByUsername {}): {:?}", username, &e);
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
