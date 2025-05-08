use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::NearMatchingResult;

pub async fn get_near_matching(
    pool: &PgPool,
    user_id: i64,
) -> Result<NearMatchingResult, Arc<CustomError>> {
    let matching = sqlx::query_as::<_, NearMatchingResult>(
        r#"
        SELECT m.id as id, m.status, m.target_dt,
            row_to_json(r) as restaurant,
            row_to_json(rm) as room,
        FROM tb_matching m
            JOIN tb_group g ON m.id = g.matching_id AND g.user_id = $1
            JOIN tb_restaurant r ON m.restaurant_id = r.id
            LEFT JOIN tb_room rm ON m.id = rm.matching_id
        WHERE m.target_dt BETWEEN CURRENT_DATE AND CURRENT_DATE + 4
        ORDER BY m.id ASC
        "#,
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetNearMatching {}): {:?}", user_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("NearMatching".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(matching)
}
