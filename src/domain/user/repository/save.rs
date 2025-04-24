use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::user::entity::User, global::errors::CustomError};

pub struct SaveUserRepoImpl {
    pool: Arc<PgPool>,
}

pub trait SaveUserRepo: Send + Sync {
    async fn save_user(&self, user: User) -> Result<i64, Arc<CustomError>>;
}

impl SaveUserRepoImpl {
    pub fn new(pool: &Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl SaveUserRepo for SaveUserRepoImpl {
    async fn save_user(&self, user: User) -> Result<i64, Arc<CustomError>> {
        save_user(&self.pool, user).await
    }
}

pub async fn save_user(pool: &PgPool, user: User) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_user (username, password, name, email, phone, 
                                        birth, gender, login_type, access_token) 
            VALUES ($1, $2, $3, $4, $5, 
                        $6, $7, $8, $9)
            ON CONFLICT (username) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(user.get_username())
    .bind(user.get_password())
    .bind(user.get_name())
    .bind(user.get_email())
    .bind(user.get_phone())
    .bind(user.get_birth())
    .bind(user.get_gender())
    .bind(user.get_login_type().to_string())
    .bind(user.get_access_token())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveUser): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("User".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
