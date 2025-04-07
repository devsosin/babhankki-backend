use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::matching::entity::Matching, global::errors::CustomError};

pub async fn get_near_matching(pool: &PgPool, user_id: i64) -> Result<Matching, Arc<CustomError>> {
    // 상세 조회 (식당, 리뷰)
    let matching = sqlx::query_as::<_, Matching>(
        "SELECT m.*
        FROM tb_matching m
        JOIN tb_matching_group g ON m.id = g.matching_id AND g.user_id = $1
        WHERE m.target_dt >= CURRENT_DATE
        ",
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
