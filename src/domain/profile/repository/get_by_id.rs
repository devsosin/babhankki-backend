use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::profile::entity::Profile, global::errors::CustomError};

pub async fn get_profile(pool: &PgPool, user_id: i64) -> Result<Profile, Arc<CustomError>> {
    let profile = sqlx::query_as::<_, Profile>(
        "SELECT * 
        FROM tb_profile
        WHERE user_id = $1
        ",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetProfile {}): {:?}", user_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("Profile".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(profile)
}
