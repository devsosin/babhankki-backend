use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::room::repository::entity::QuestionResult, global::errors::CustomError};

// question content 연결해서 가져와야함
pub async fn get_questions(
    pool: &PgPool,
    user_id: i64,
    room_id: i32,
) -> Result<Vec<QuestionResult>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, QuestionResult>(
        "
        WITH AuthorityCheck AS (
            SELECT 1
            FROM tb_room r
                JOIN tb_matching m ON m.id = r.matching_id
                JOIN tb_group g ON m.id = g.matching_id
            WHERE r.id = $2 AND g.user_id = $1
        )
        SELECT q.id, c.id AS content_id, c.content_type, c.question
        FROM tb_question q
            JOIN tb_content c ON c.id = q.content_id
        WHERE room_id = $2 AND EXISTS (SELECT 1 FROM AuthorityCheck)",
    )
    .bind(user_id)
    .bind(room_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetQuestions): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("Questions".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}

pub async fn get_question_votes(
    pool: &PgPool,
    user_id: i64,
    room_id: i32,
) -> Result<Vec<i32>, Arc<CustomError>> {
    let rows = sqlx::query(
        "
        WITH AuthorityCheck AS (
            SELECT 1
            FROM tb_room r
                JOIN tb_matching m ON m.id = r.matching_id
                JOIN tb_group g ON m.id = g.matching_id
            WHERE r.id = $2 AND g.user_id = $1
        )
        SELECT answer
        FROM tb_question_vote
        WHERE room_id = $2 AND EXISTS (SELECT 1 FROM AuthorityCheck)",
    )
    .bind(user_id)
    .bind(room_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetQuestionVotes): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("QuestionVotes".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows.iter().map(|row| row.get("answer")).collect())
}
