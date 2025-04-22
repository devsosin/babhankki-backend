use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::profile::entity::Profile, global::errors::CustomError};

pub async fn save_profile(pool: &PgPool, profile: Profile) -> Result<(), Arc<CustomError>> {
    let _ = sqlx::query(
        "INSERT INTO tb_profile (user_id, nickname, regions, image_key, proof_key, mbti, score) 
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (nickname) DO NOTHING
            RETURNING user_id;
    ",
    )
    .bind(profile.get_user_id())
    .bind(profile.get_nickname())
    .bind(profile.get_regions())
    .bind(profile.get_image_key())
    .bind(profile.get_proof_key())
    .bind(profile.get_mbti())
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

    Ok(())
}
