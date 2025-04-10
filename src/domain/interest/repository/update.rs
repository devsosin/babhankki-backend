use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::UpdateResult, errors::CustomError};

pub async fn update_interest(pool: &PgPool, interest_id: i32) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, UpdateResult>(
        r"
        WITH InterestExists AS (
            SELECT id, is_active
            FROM tb_interest
            WHERE id = $1
        ),
        UpdateInterest AS (
            UPDATE tb_interest SET is_active = NOT is_active
            WHERE id = $1 
            RETURNING id
        )
        SELECT 
            EXISTS (SELECT 1 FROM InterestExists) AS is_exist,
            true AS is_authorized,
            false AS is_duplicated,
            (SELECT COUNT(*) FROM UpdateInterest) AS update_count;
    ",
    )
    .bind(interest_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(UpdateInterest {}): {:?}", interest_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("Interest".to_string())));
    }

    Ok(())
}
