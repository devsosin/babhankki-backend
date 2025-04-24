use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::report::entity::Report, global::errors::CustomError};

pub async fn save_report(pool: &PgPool, report: Report) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query(
        "
        With MatchingCheck AS (
            SELECT m.id AS matching_id
            FROM tb_matching m
                JOIN tb_group g ON m.id = g.matching_id AND g.user_id = $1
            WHERE m.id = $2
        ),
        ReportUserCheck AS (
            SELECT g.user_id AS reported_id
            FROM tb_matching m
                JOIN tb_group g ON m.id = g.matching_id AND g.user_id = $3
            WHERE m.id = $2
        )
        INSERT INTO tb_report (user_id, matching_id, reported_id, reason) 
            SELECT $1, matching_id, reported_id, $4
            FROM MatchingCheck
                CROSS JOIN ReportUserCheck
            RETURNING id;
    ",
    )
    .bind(report.get_user_id())
    .bind(report.get_matching_id())
    .bind(report.get_reported_id())
    .bind(report.get_reason())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveReport): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("Report".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
