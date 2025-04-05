use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::personal::entity::PersonalitiesTest, global::errors::CustomError};

pub async fn get_test_by_user_id(
    pool: &PgPool,
    user_id: i64,
) -> Result<PersonalitiesTest, Arc<CustomError>> {
    let row = sqlx::query_as::<_, PersonalitiesTest>(
        "SELECT * FROM tb_personalities_test WHERE user_id=$1 ORDER BY -id",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetReviewQuestions): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("ReviewQuestions".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(row)
}
