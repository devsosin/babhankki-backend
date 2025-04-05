use std::sync::Arc;

use sqlx::{Executor, Postgres, Row, Transaction};

use crate::{domain::review::entity::Review, global::errors::CustomError};

pub async fn save_review(
    transaction: &mut Transaction<'_, Postgres>,
    review: Review,
) -> Result<i32, Arc<CustomError>> {
    let query = sqlx::query(
        "INSERT INTO tb_review (user_id, prefer_id, feedback) 
            VALUES ($1, $2, $3)
            RETURNING id;
    ",
    )
    .bind(review.get_user_id())
    .bind(review.get_prefer_id())
    .bind(review.get_feedback());

    let result = transaction.fetch_one(query).await.map_err(|e| {
        let err_msg = format!("Error(SaveMatchingQueue): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("MatchingQueue".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
