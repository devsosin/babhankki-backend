use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::banner::entity::Banner, global::errors::CustomError};

pub async fn get_banners(
    pool: &PgPool,
    is_active: &Option<bool>,
) -> Result<Vec<Banner>, Arc<CustomError>> {
    let mut query = "SELECT * FROM tb_banner".to_string();
    match is_active {
        Some(active) => query.push_str(format!(" WHERE is_active = {}", active).as_str()),
        None => {}
    }
    let rows = sqlx::query_as::<_, Banner>(&query)
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetBanners): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("Banner".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
