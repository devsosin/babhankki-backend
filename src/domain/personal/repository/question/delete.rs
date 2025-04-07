use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::DeleteResult, errors::CustomError};

pub async fn delete_question(pool: &PgPool, question_id: i32) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, DeleteResult>(
        r"
        WITH DeleteQuestion AS (
            DELETE FROM tb_personal_question
            WHERE id = $1
            RETURNING id
        )
        SELECT 
            true AS is_exist,
            true AS is_authorized,
            (SELECT COUNT(*) FROM DeleteQuestion) AS delete_count
        ",
    )
    .bind(question_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(DeletePersonalQuestion {}): {:?}", question_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Box::new(err)
    })?;

    if result.get_count() == 0 {
        return Err(Arc::new(CustomError::NotFound(
            "PersonalQuestion".to_string(),
        )));
    }

    Ok(())
}
