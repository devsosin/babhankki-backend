use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::review::entity::Review, global::errors::CustomError};

pub async fn save_review(pool: &PgPool, review: Review) -> Result<i64, Arc<CustomError>> {
    // 리뷰 작성은 끝나고나서?
    let result = sqlx::query(
        "
        WITH AuthorityCheck AS (
            SELECT id
            FROM tb_matching m
                JOIN tb_matching_group g ON g.matching_id = m.id AND g.user_id = $1
            WHERE m.id = $2 AND m.status = 'finish'
        )
        INSERT INTO tb_review (matching_id, user_id, prefer_id, 
                            is_good_restaurant, restaurant_prefer_ids, restaurant_feedback, reason, feedback) 
            SELECT (id, $1, $3, $4, $5, $6, $7, $8)
            FROM AuthorityCheck
            RETURNING id;
    ",
    )
    .bind(review.get_user_id())
    .bind(review.get_matching_id())
    .bind(review.get_prefer_id())
    .bind(review.get_is_good_restaurant())
    .bind(review.get_restaurant_prefer_ids())
    .bind(review.get_restaurant_feedback())
    .bind(review.get_reason())
    .bind(review.get_feedback()).fetch_one(pool).await.map_err(|e| {
        let err_msg = format!("Error(SaveReview): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Unauthorized("ReviewRole".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
