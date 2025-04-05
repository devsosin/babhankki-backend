use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::UpdateResult, errors::CustomError};

pub async fn update_question(pool: &PgPool, question_id: i32) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, UpdateResult>(
        r"
        WITH QuestionExists AS (
            SELECT id, is_active
            FROM tb_personal_question
            WHERE id = $1
        ),
        UpdateQuestion AS (
            UPDATE tb_personal_question SET is_active = NOT is_active
            WHERE id = $1 
            RETURNING id
        )
        SELECT 
            EXISTS (SELECT 1 FROM QuestionExists) AS is_exist,
            true AS is_authorized,
            false AS is_duplicated,
            (SELECT COUNT(*) FROM UpdateQuestion) AS update_count;
    ",
    )
    .bind(question_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(UpdatePersonalQuestion {}): {:?}", question_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound(
            "PersonalQuestion".to_string(),
        )));
    }

    Ok(())
}
