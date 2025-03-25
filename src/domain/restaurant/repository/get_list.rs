use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::restaurant::entity::Restaurant, global::errors::CustomError};

pub async fn get_restaurants(pool: &PgPool) -> Result<Vec<Restaurant>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, Restaurant>("SELECT * FROM tb_restaurant")
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetRestaurants): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("Restaurant".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
