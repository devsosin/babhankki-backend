use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::personal::entity::PersonalQuestion, global::errors::CustomError};

pub async fn get_questions(
    pool: &PgPool,
    is_active: &Option<bool>,
) -> Result<Vec<PersonalQuestion>, Arc<CustomError>> {
    let mut query = "SELECT * FROM tb_personal_question".to_string();
    match is_active {
        Some(active) => query.push_str(format!(" WHERE is_active = {}", active).as_str()),
        None => {}
    }
    let rows = sqlx::query_as::<_, PersonalQuestion>(&query)
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetPersonalQuestions): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("PersonalQuestions".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
