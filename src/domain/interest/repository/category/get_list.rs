use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::interest::entity::Category, global::errors::CustomError};

pub async fn get_categories(pool: &PgPool) -> Result<Vec<Category>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, Category>("SELECT * FROM tb_interest_category")
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetInterestCategories): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("InterestCategories".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
