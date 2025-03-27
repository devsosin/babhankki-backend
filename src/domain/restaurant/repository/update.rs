use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    domain::restaurant::entity::RestaurantUpdate,
    global::{constants::UpdateResult, errors::CustomError},
};

pub async fn update_restaurant(
    pool: &PgPool,
    restaurant_update: RestaurantUpdate,
) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, UpdateResult>(
        r"
        WITH RestaurantExists AS (
            SELECT id, name
            FROM tb_restaurant
            WHERE id = $1
        ),
        DuplicateCheck AS (
            SELECT EXISTS (
                SELECT 1
                FROM tb_restaurant 
                WHERE map_key = $2 AND id != $1
            ) AS is_duplicate
        ),
        UpdateRestaurant AS (
            UPDATE tb_restaurant SET map_key = $2, name = $3, image_key = $4, city = $5, region = $6
            WHERE id = $1 
            RETURNING id
        )
        SELECT 
            EXISTS (SELECT 1 FROM RestaurantExists) AS is_exist,
            true AS is_authorized,
            (SELECT is_duplicate FROM DuplicateCheck) AS is_duplicated,
            (SELECT COUNT(*) FROM UpdateRestaurant) AS update_count;
    ",
    )
    .bind(restaurant_update.get_id())
    .bind(restaurant_update.get_map_key())
    .bind(restaurant_update.get_name())
    .bind(restaurant_update.get_image_key())
    .bind(restaurant_update.get_city())
    .bind(restaurant_update.get_region())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!(
            "Error(UpdateRestaurant {}): {:?}",
            restaurant_update.get_id(),
            e
        );
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("Restaurant".to_string())));
    } else if result.get_duplicated() {
        return Err(Arc::new(CustomError::Duplicated("Restaurant".to_string())));
    }

    Ok(())
}
