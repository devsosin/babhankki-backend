use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::review::entity::ReviewAnswer, global::errors::CustomError};

pub async fn save_answer(pool: &PgPool, answer: ReviewAnswer) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_review_answer (is_good, answer) 
            VALUES ($1, $2)
            RETURNING id;
    ",
    )
    .bind(answer.is_good())
    .bind(answer.get_answer())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveReviewAnswer): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("ReviewAnswer".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
