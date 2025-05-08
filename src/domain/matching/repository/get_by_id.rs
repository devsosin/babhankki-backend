use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::MatchingDetailResult;

pub async fn get_matching(
    pool: &PgPool,
    user_id: i64,
    matching_id: i32,
) -> Result<MatchingDetailResult, Arc<CustomError>> {
    let matching = sqlx::query_as::<_, MatchingDetailResult>(
        "
        SELECT m.id as id, m.status as status, m.target_dt as target_dt,
            row_to_json(r) as restaurant,
            row_to_json(rv) as review
        FROM tb_matching m
            JOIN tb_group g ON m.id = g.matching_id AND g.user_id = $1
            JOIN tb_restaurant r ON m.restaurant_id = r.id
            LEFT JOIN tb_review rv ON rv.matching_id = m.id AND rv.user_id = $1
        WHERE m.id = $2;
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
