use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::banner::entity::Banner, global::errors::CustomError};

pub async fn save_banner(pool: &PgPool, banner: Banner) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_banner (image_key, is_active) 
            VALUES ($1, $2)
            ON CONFLICT (image_key) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(banner.get_image_key())
    .bind(banner.is_active())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveBanner): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("Banner".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
