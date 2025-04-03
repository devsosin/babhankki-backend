use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::profile::entity::Profile, global::errors::CustomError};

pub async fn save_profile(pool: &PgPool, profile: Profile) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_profile (user_id, image_key, mbti, bigfive, score) 
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (file_key) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(profile.get_user_id())
    .bind(profile.get_image_key())
    .bind(profile.get_mbti())
    .bind(profile.get_bigfive())
    .bind(profile.get_score())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveProfile): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("Profile".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
