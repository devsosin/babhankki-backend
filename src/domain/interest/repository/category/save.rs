use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::interest::entity::Category, global::errors::CustomError};

pub async fn save_category(pool: &PgPool, category: Category) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_interest_category (category) 
            VALUES ($1)
            ON CONFLICT (category) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(category.get_category())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveInterestCategory): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("InterestCategory".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
