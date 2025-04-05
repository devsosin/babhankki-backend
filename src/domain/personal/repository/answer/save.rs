use std::sync::Arc;

use sqlx::{Executor, Postgres, Row, Transaction};

use crate::{domain::personal::entity::PersonalAnswer, global::errors::CustomError};

pub async fn save_answers(
    transaction: &mut Transaction<'_, Postgres>,
    test_id: i64,
    answers: Vec<PersonalAnswer>,
) -> Result<Vec<i64>, Arc<CustomError>> {
    let mut param_vec: Vec<String> = Vec::new();

    let mut index = 1;

    for i in 0..answers.len() {
        let target_idx = index + i * 2 + 1;
        index = target_idx;
        param_vec.push(format!("($1, ${}, ${})", target_idx, target_idx + 1));
    }

    let query = format!(
        "INSERT INTO tb_personal_answer (test_id, question_id, answer) 
            VALUES {}
            RETURNING id;
    ",
        param_vec.join(", ").as_str()
    );

    let mut query_builder = sqlx::query(&query).bind(test_id);

    for answer in &answers {
        query_builder = query_builder.bind(answer.get_question_id());
        query_builder = query_builder.bind(answer.get_answer());
    }

    let result = transaction.fetch_one(query_builder).await.map_err(|e| {
        let err_msg = format!("Error(SavePersonalAnswers): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("PersonalAnswers".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let ids = result.get("id");
    Ok(ids)
}
