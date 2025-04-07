use std::sync::Arc;

use sqlx::{Executor, Postgres, Row, Transaction};

use crate::{domain::review::entity::Review, global::errors::CustomError};

pub async fn save_review(
    transaction: &mut Transaction<'_, Postgres>,
    review: Review,
) -> Result<i64, Arc<CustomError>> {
    let query = sqlx::query(
        "
        WITH AuthorityCheck AS (
            SELECT id
            FROM tb_matching m
            JOIN tb_matching_group g ON g.matching_id = m.id AND g.user_id = $1
            WHERE m.id = $2
        )
        INSERT INTO tb_review (matching_id, user_id, prefer_id, feedback) 
            SELECT (id, $1, $3, $4)
            FROM AuthorityCheck
            RETURNING id;
    ",
    )
    .bind(review.get_user_id())
    .bind(review.get_matching_id())
    .bind(review.get_prefer_id())
    .bind(review.get_feedback());

    let result = transaction.fetch_one(query).await.map_err(|e| {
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
