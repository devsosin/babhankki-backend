use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::review::entity::Review, global::errors::CustomError};

pub async fn get_reviews(pool: &PgPool, user_id: i64) -> Result<Vec<Review>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, Review>("SELECT * FROM tb_review WHERE user_id=$1")
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetReviewQuestions): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("ReviewQuestions".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
