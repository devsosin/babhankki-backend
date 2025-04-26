use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    domain::room::entity::{SelsoQuiz, SelsoVote},
    global::errors::CustomError,
};

pub async fn get_selso_quiz(
    pool: &PgPool,
    user_id: i64,
    room_id: i32,
    target_id: i64,
) -> Result<SelsoQuiz, Arc<CustomError>> {
    let row = sqlx::query_as::<_, SelsoQuiz>(
        "
        WITH AuthorityCheck AS (
            SELECT 1
            FROM tb_room r
                JOIN tb_matching m ON m.id = r.matching_id
                JOIN tb_group g ON m.id = g.matching_id
            WHERE r.id = $2 AND g.user_id = $1
        )
        SELECT *
        FROM tb_selso_quiz
        WHERE room_id = $2 AND user_id = $3
            AND EXISTS (SELECT 1 FROM AuthorityCheck)",
    )
    .bind(user_id)
    .bind(room_id)
    .bind(target_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetSelsoQuiz): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("SelsoQuiz".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(row)
}

pub async fn get_selso_vote(
    pool: &PgPool,
    user_id: i64,
    quiz_id: i64,
) -> Result<SelsoVote, Arc<CustomError>> {
    let row = sqlx::query_as::<_, SelsoVote>(
        "
        SELECT *
        FROM tb_selso_vote
        WHERE quiz_id = $2 AND user_id = $1
        ",
    )
    .bind(user_id)
    .bind(quiz_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetSelsoVote): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("SelsoVote".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(row)
}
