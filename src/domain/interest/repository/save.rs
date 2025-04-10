use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::interest::entity::Interest, global::errors::CustomError};

pub async fn save_interest(pool: &PgPool, interest: Interest) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_interest (category_id, interest) 
            VALUES ($1, $2)
            ON CONFLICT (interest) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(interest.get_category_id())
    .bind(interest.get_interest())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveInterest): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("Interest".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
