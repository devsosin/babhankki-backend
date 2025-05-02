use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::InterestResult;

pub async fn get_interests(
    pool: &PgPool,
    is_active: &Option<bool>,
) -> Result<Vec<InterestResult>, Arc<CustomError>> {
    let where_qry = match is_active {
        Some(active) => format!(" WHERE is_active = {}", active),
        None => "".to_string(),
    };
    let query = format!(
        r#"
        SELECT c.id as category_id, c.name as category_name,
            COALESCE(json_agg(i), '[]'::json) as interests
        FROM tb_interest i 
            JOIN tb_interest_category c ON c.id = i.category_id
        {}
        GROUP BY c.id
        ORDER BY c.id
        "#,
        where_qry
    );

    let rows = sqlx::query_as::<_, InterestResult>(&query)
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetInterests): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                sqlx::Error::RowNotFound => CustomError::NotFound("Interest".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
