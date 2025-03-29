use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::restaurant::entity::Restaurant, global::errors::CustomError};

pub async fn save_restaurant(
    pool: &PgPool,
    restaurant: Restaurant,
) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_restaurant (name, map_key, image_key, city, region) 
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (map_key) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(restaurant.get_name())
    .bind(restaurant.get_map_key())
    .bind(restaurant.get_image_key())
    .bind(restaurant.get_city())
    .bind(restaurant.get_region())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveRestaurant): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("Restaurant".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
