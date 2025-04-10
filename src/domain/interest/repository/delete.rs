use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::DeleteResult, errors::CustomError};

pub async fn delete_interest(pool: &PgPool, interest_id: i32) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, DeleteResult>(
        r"
        WITH DeleteInterest AS (
            DELETE FROM tb_interest
            WHERE id = $1
            RETURNING id
        )
        SELECT 
            true AS is_exist,
            true AS is_authorized,
            (SELECT COUNT(*) FROM DeleteInterest) AS delete_count
        ",
    )
    .bind(interest_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(DeleteInterest {}): {:?}", interest_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Box::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("Interest".to_string())));
    }

    Ok(())
}
