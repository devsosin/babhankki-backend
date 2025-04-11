use std::sync::Arc;

use serde_json::Value;
use sqlx::{PgPool, Row, postgres::PgRow};

use crate::{domain::interest::dto::response::Interest, global::errors::CustomError};

use super::entity::InterestResult;

impl<'r> sqlx::FromRow<'r, PgRow> for InterestResult {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        let category_id: i32 = row.try_get("category_id")?;
        let category_name: String = row.try_get("category_name")?;
        let interests_json: Value = row.try_get("interests")?;

        let interests: Vec<Interest> =
            serde_json::from_value(interests_json).map_err(|e| sqlx::Error::Decode(Box::new(e)))?;

        Ok(Self::new(category_id, category_name, interests))
    }
}

pub async fn get_interests(
    pool: &PgPool,
    is_active: &Option<bool>,
) -> Result<Vec<InterestResult>, Arc<CustomError>> {
    let where_qry = match is_active {
        Some(active) => format!(" WHERE is_active = {}", active),
        None => "".to_string(),
    };
    let query = format!(
        r#"SELECT c.id as category_id, c.name as category_name,
            COALESCE(json_agg(i), '[]'::json) as interests
         FROM tb_interest i 
            JOIN tb_interest_category c ON c.id = i.category_id
        {}
         GROUP BY c.id"#,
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
