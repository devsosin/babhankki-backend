use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::review::entity::Review, global::errors::CustomError};

pub async fn get_review(
    pool: &PgPool,
    user_id: i64,
    review_id: i64,
) -> Result<Review, Arc<CustomError>> {
    let rows =
        sqlx::query_as::<_, Review>("SELECT * FROM tb_review WHERE user_id=$1 AND review_id=$2")
            .bind(user_id)
            .bind(review_id)
            .fetch_one(pool)
            .await
            .map_err(|e| {
                let err_msg = format!("Error(GetReview): {:?}", &e);
                tracing::error!("{}", err_msg);

                let err = match e {
                    sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                    sqlx::Error::RowNotFound => CustomError::NotFound("Review".to_string()),
                    _ => CustomError::Unexpected(e.into()),
                };

                Arc::new(err)
            })?;

    Ok(rows)
}
