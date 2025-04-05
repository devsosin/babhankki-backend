use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::review::entity::ReviewQuestion, global::errors::CustomError};

pub async fn save_question(
    pool: &PgPool,
    question: ReviewQuestion,
) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_review_question (question, answers) 
            VALUES ($1, $2)
            ON CONFLICT (question) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(question.get_question())
    .bind(question.get_answers())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveReviewQuestion): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("ReviewQuestion".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
