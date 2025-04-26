use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::UpdateResult, errors::CustomError};

pub async fn update_selso_quiz(
    pool: &PgPool,
    user_id: i64,
    quiz_id: i64,
) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, UpdateResult>(
        r"
        UPDATE tb_selso_quiz SET is_open = NOT is_open
        WHERE id = $2 AND user_id = $1
        RETURNING id;
    ",
    )
    .bind(user_id)
    .bind(quiz_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(UpdateSelsoQuiz {}): {:?}", quiz_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("SelsoQuiz".to_string())));
    }

    Ok(())
}
