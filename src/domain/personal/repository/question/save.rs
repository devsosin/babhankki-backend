use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::personal::entity::PersonalQuestion, global::errors::CustomError};

pub async fn save_question(
    pool: &PgPool,
    question: PersonalQuestion,
) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_personal_question (pq_type, question, answers) 
            VALUES ($1, $2, $3)
            ON CONFLICT (question) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(question.get_pq_type())
    .bind(question.get_question())
    .bind(question.get_answers())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SavePersonalQuestion): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("PersonalQuestion".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
