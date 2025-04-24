use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::{domain::user::entity::User, global::errors::CustomError};

pub struct GetUserByUsernameRepoImpl {
    pool: Arc<PgPool>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct UserResult {
    id: i64,
    login_type: String,
    username: String,
    password: String,

    email: String,
    phone: Option<String>,

    is_admin: bool,

    has_profile: bool,
}

impl UserResult {
    pub fn to_user(&self) -> User {
        User::new(
            self.username.to_string(),
            self.password.to_string(),
            self.email.to_string(),
            self.phone.to_owned(),
            None,
            None,
            None,
            self.login_type.to_string(),
        )
        .id(self.id)
        .is_admin(self.is_admin)
        .build()
    }

    pub fn get_has_profile(&self) -> bool {
        self.has_profile
    }
}

pub trait GetUserByUsernameRepo: Send + Sync {
    async fn get_by_username(&self, username: &str) -> Result<UserResult, Arc<CustomError>>;
}

impl GetUserByUsernameRepoImpl {
    pub fn new(pool: &Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl GetUserByUsernameRepo for GetUserByUsernameRepoImpl {
    async fn get_by_username(&self, username: &str) -> Result<UserResult, Arc<CustomError>> {
        _get_by_username(&self.pool, username).await
    }
}

async fn _get_by_username(pool: &PgPool, username: &str) -> Result<UserResult, Arc<CustomError>> {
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
