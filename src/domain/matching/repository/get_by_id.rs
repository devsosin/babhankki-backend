use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::MatchingResult;

pub async fn get_matching(
    pool: &PgPool,
    user_id: i64,
    matching_id: i32,
) -> Result<MatchingResult, Arc<CustomError>> {
    // 상세 조회 (식당, 리뷰)
    let matching = sqlx::query_as::<_, MatchingResult>(
        "
        SELECT m.id as id, m.status as status, m.target_dt as target_dt,
            r.id as rst_id, r.name as rst_name, r.map_key as rst_map_key, 
            r.image_key as rst_image_key, r.city as rst_city, r.region as rst_region,
            c.id as chat_id, c.created_at as chat_created_at
        FROM tb_matching m
            JOIN tb_matching_group g ON m.id = g.matching_id AND g.user_id = $1
            LEFT JOIN tb_restaurant r ON m.restaurant_id = r.id
            LEFT JOIN tb_chatroom c ON c.matching_id = m.id
        WHERE m.id = $2
        ",
    )
    .bind(user_id)
    .bind(matching_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetMatching {}): {:?}", user_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("Matching".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(matching)
}
