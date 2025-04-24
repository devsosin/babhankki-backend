use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::report::entity::Report, global::errors::CustomError};

pub async fn get_reports(pool: &PgPool) -> Result<Vec<Report>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, Report>("SELECT * FROM tb_report")
        .fetch_all(pool)
        .await
        .map_err(|e| {
            let err_msg = format!("Error(GetReports): {:?}", &e);
            tracing::error!("{}", err_msg);

            let err = match e {
                sqlx::Error::Database(_) => CustomError::DatabaseError(e),
                // sqlx::Error::RowNotFound => CustomError::NotFound("Matchings".to_string()),
                _ => CustomError::Unexpected(e.into()),
            };

            Arc::new(err)
        })?;

    Ok(rows)
}
