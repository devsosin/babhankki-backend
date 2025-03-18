use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::user::entity::User, global::errors::CustomError};

pub struct GetUserByUsernameRepoImpl {
    pool: Arc<PgPool>,
}

pub trait GetUserByUsernameRepo: Send + Sync {
    async fn get_by_username(&self, username: &str) -> Result<User, Arc<CustomError>>;
}

impl GetUserByUsernameRepoImpl {
    pub fn new(pool: &Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl GetUserByUsernameRepo for GetUserByUsernameRepoImpl {
    async fn get_by_username(&self, username: &str) -> Result<User, Arc<CustomError>> {
        _get_by_username(&self.pool, username).await
    }
}

async fn _get_by_username(pool: &PgPool, username: &str) -> Result<User, Arc<CustomError>> {
    let row = sqlx::query_as::<_, User>("SELECT * FROM tb_user WHERE username = $1")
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
