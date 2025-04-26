use std::sync::Arc;

use sqlx::{Executor, PgPool, Postgres, Row, Transaction};

use crate::{
    domain::room::entity::{Question, QuestionVote},
    global::errors::CustomError,
};

pub async fn save_questions(
    transaction: &mut Transaction<'_, Postgres>,
    questions: Vec<Question>,
) -> Result<Vec<i64>, Arc<CustomError>> {
    let mut query = "INSERT INTO tb_question(room_id, content_id) VALUES ".to_string();
    let mut values = Vec::with_capacity(questions.len());

    for (i, _) in questions.iter().enumerate() {
        values.push(format!("($1, ${})", i + 1));
    }
    query.push_str(&values.join(", "));
    query.push_str(" RETURNING id");

    let mut query_builder = sqlx::query(&query).bind(questions.get(0).unwrap().get_room_id());

    for question in &questions {
        query_builder = query_builder.bind(question.get_content_id());
    }

    let rows = transaction.fetch_all(query_builder).await.map_err(|e| {
        let err_msg = format!("Save(SelsoQuiz): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(rows.into_iter().map(|row| row.get("id")).collect())
}

pub async fn save_question_vote(
    pool: &PgPool,
    question_vote: QuestionVote,
) -> Result<i64, Arc<CustomError>> {
    // 해당 room 권한 있는지 체크
    let result = sqlx::query(
        r"
        WITH AuthorityCheck AS (
            SELECT 1
            FROM tb_room r
                JOIN tb_matching m ON m.id = r.matching_id
                JOIN tb_group g ON m.id = g.matching_id
            WHERE r.id = $2 AND g.user_id = $1
        )
        INSERT INTO tb_question_vote(user_id, room_id, answer)
        SELECT $1, $2, $3
        FROM AuthorityCheck
        RETURNING id
        ",
    )
    .bind(question_vote.get_user_id())
    .bind(question_vote.get_room_id())
    .bind(question_vote.get_answer())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Save(QuestionVote): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("QuestionVote".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(result.get("id"))
}
