use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::DeleteResult, errors::CustomError};

pub async fn delete_category(pool: &PgPool, category_id: i32) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, DeleteResult>(
        r"
        WITH DeleteCategory AS (
            DELETE FROM tb_interest_category
            WHERE id = $1
            RETURNING id
        )
        SELECT 
            true AS is_exist,
            true AS is_authorized,
            (SELECT COUNT(*) FROM DeleteCategory) AS delete_count
        ",
    )
    .bind(category_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(DeleteInterestCategory {}): {:?}", category_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Box::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound(
            "InterestCategory".to_string(),
        )));
    }

    Ok(())
}
