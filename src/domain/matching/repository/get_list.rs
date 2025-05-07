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
            row_to_json(r) as restaurant,
            true as is_participated,
            '[]'::json as participants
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
            row_to_json(r) as restaurant,
            COALESCE(BOOL_OR(g.user_id = $1), false) as is_participated,
            COALESCE(
                json_agg(
                json_build_object(
                    'gender', u.gender,
                        'interests', COALESCE(
                        (
                            SELECT ARRAY_AGG(i2.name)
                            FROM tb_user_interest ui2
                            JOIN tb_interest i2 ON ui2.interest_id = i2.id
                            WHERE ui2.user_id = u.id
                        ),
                        ARRAY[]::text[]
                        )
                    )
                ) FILTER (WHERE u.id IS NOT NULL),
                '[]'::json
            ) as participants
        FROM tb_matching m
            JOIN tb_restaurant r ON r.id = m.restaurant_id 
            LEFT JOIN tb_group g ON m.id = g.matching_id
            LEFT JOIN tb_user u ON g.user_id = u.id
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
