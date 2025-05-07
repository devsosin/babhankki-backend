use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::MatchingResult;

pub async fn get_matchings_with_month(
    pool: &PgPool,
    user_id: i64,
    ym: &str,
) -> Result<Vec<MatchingResult>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, MatchingResult>(
        r#"
        SELECT m.id as id, m.status as status, m.target_dt as target_dt,
        r.id as rst_id, r.name as rst_name, r.map_key as rst_map_key, r.image_key as rst_image_key, r.city as rst_city, r.region as rst_region,
        true as is_participated,
        ARRAY[]::TEXT[] as participants
        FROM tb_matching m
            JOIN tb_restaurant r ON r.id = m.restaurant_id 
            JOIN tb_group g ON m.id = g.matching_id AND g.user_id = $1
        WHERE m.target_dt >= $2::date 
            AND m.target_dt < ($2::date + interval '1 month')
        ORDER BY m.target_dt
        "#,
    )
    .bind(user_id)
    .bind(format!("{}-01", ym))
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetMatchingsMonth): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            // sqlx::Error::RowNotFound => CustomError::NotFound("Matchings".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}

pub async fn get_matchings(
    pool: &PgPool,
    user_id: i64,
) -> Result<Vec<MatchingResult>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, MatchingResult>(
        r#"
        SELECT m.id as id, m.status as status, m.target_dt as target_dt,
            r.id as rst_id, r.name as rst_name, r.map_key as rst_map_key, r.image_key as rst_image_key, r.city as rst_city, r.region as rst_region,
            COALESCE(BOOL_OR(g.user_id = $1), false) as is_participated,
            COALESCE(array_agg(p.mbti) FILTER (WHERE p.mbti IS NOT NULL), ARRAY[]::text[]) as participants
        FROM tb_matching m
            JOIN tb_restaurant r ON r.id = m.restaurant_id 
            LEFT JOIN tb_group g ON m.id = g.matching_id
            LEFT JOIN tb_profile p ON g.user_id = p.user_id
        WHERE m.target_dt >= NOW() 
        GROUP BY m.id, r.id
        ORDER BY m.id
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetMatchings): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            // sqlx::Error::RowNotFound => CustomError::NotFound("Matchings".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
