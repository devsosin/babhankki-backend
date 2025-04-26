use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{
    domain::room::entity::{SelsoQuiz, SelsoVote},
    global::errors::CustomError,
};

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
    .bind(serde_json::to_value(selso_quiz.get_answer()).unwrap())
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

pub async fn save_selso_vote(
    pool: &PgPool,
    selso_vote: SelsoVote,
) -> Result<i64, Arc<CustomError>> {
    // 그룹에 속한 인원인지 체크 필요
    let result = sqlx::query(
        r#"
        WITH AuthorityCheck AS (
            SELECT 1
            FROM tb_selso_quiz
            WHERE id = $2 AND user_id != $1
        )
        INSERT INTO tb_selso_vote(user_id, quiz_id, answer) 
            SELECT $1, $2, $3
            FROM AuthorityCheck
            RETURNING id
    "#,
    )
    .bind(selso_vote.get_user_id())
    .bind(selso_vote.get_quiz_id())
    .bind(selso_vote.get_answer())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Save(SelsoVote): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => {
                CustomError::ValidationError("권한이 없습니다.".to_string())
            }
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
