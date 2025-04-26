use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::room::entity::SelsoQuiz, global::errors::CustomError};

pub async fn save_selso_quiz(
    pool: &PgPool,
    selso_quiz: SelsoQuiz,
) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query(
        r#"
        INSERT INTO tb_selso_quiz(room_id, user_id, answer) 
            VALUES ($1, $2, $3)
            RETURNING id
    "#,
    )
    .bind(selso_quiz.get_room_id())
    .bind(selso_quiz.get_user_id())
    .bind(selso_quiz.get_answer())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Save(SelsoQuiz): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
