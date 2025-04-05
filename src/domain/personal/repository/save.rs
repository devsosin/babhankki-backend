use std::sync::Arc;

use sqlx::{Executor, Postgres, Row, Transaction};

use crate::{domain::personal::entity::PersonalitiesTest, global::errors::CustomError};

pub async fn save_test(
    transaction: &mut Transaction<'_, Postgres>,
    perosnal_test: PersonalitiesTest,
) -> Result<i64, Arc<CustomError>> {
    let query = sqlx::query(
        "INSERT INTO tb_personalities_test (user_id) 
            VALUES ($1)
            RETURNING id;
    ",
    )
    .bind(perosnal_test.get_user_id());

    let result = transaction.fetch_one(query).await.map_err(|e| {
        let err_msg = format!("Error(SavePersonalTest): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("PersonalTest".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
