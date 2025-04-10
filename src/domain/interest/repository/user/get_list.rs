use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::interest::repository::entity::InterestResult, global::errors::CustomError};

pub async fn get_user_interests(
    pool: &PgPool,
    user_id: i64,
) -> Result<Vec<InterestResult>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, InterestResult>(
        "
        SELECT c.id as category_id, c.category as category_name,
            ARRAY_AGG((i.id as id, i.interest as name)) as interests: Vec<Interest>
        FROM tb_user_interest u
            JOIN tb_interest i  ON u.interest_id = i.id
            JOIN tb_interest_category c ON c.id = i.category_id
        WHERE u.user_id = $1
        GROUP BY c.id
        ",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetUserInterests): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("UserInterests".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
