use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::UpdateResult, errors::CustomError};

pub async fn update_answer(pool: &PgPool, answer_id: i32) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, UpdateResult>(
        r"
        WITH AnswerExists AS (
            SELECT id, is_active
            FROM tb_review_answer
            WHERE id = $1
        ),
        UpdateAnswer AS (
            UPDATE tb_review_answer SET is_active = NOT is_active
            WHERE id = $1 
            RETURNING id
        )
        SELECT 
            EXISTS (SELECT 1 FROM AnswerExists) AS is_exist,
            true AS is_authorized,
            false AS is_duplicated,
            (SELECT COUNT(*) FROM UpdateAnswer) AS update_count;
    ",
    )
    .bind(answer_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(UpdateReviewAnswer {}): {:?}", answer_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("ReviewAnswer".to_string())));
    }

    Ok(())
}
