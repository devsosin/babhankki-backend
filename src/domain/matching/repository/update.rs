use std::sync::Arc;

use sqlx::{Executor, Postgres, Row, Transaction};

use crate::{domain::matching::constants::status::MatchingStatus, global::errors::CustomError};

const MIN_MEMBERS: i32 = 5;

pub async fn update_matching(
    transaction: &mut Transaction<'_, Postgres>,
    matching_id: i32,
    status: MatchingStatus,
) -> Result<Vec<i64>, Arc<CustomError>> {
    let condition = match &status {
        MatchingStatus::WAIT => "AND (SELECT cnt FROM MemberCheck) < $3",
        MatchingStatus::CONFIRM => "AND (SELECT cnt FROM MemberCheck) >= $3",
        _ => "",
    };

    let query_str = format!(
        r"
        WITH MemberCheck AS (
            SELECT COUNT(*) AS cnt
            FROM tb_matching m
                JOIN tb_group g ON m.id = g.matching_id AND m.id = $1
        ),
        UpdateMatching AS (
            UPDATE tb_matching SET status = $2
            WHERE id = $1 {}
            RETURNING id
        )
        SELECT user_id
        FROM tb_group
        WHERE matching_id = (SELECT id FROM UpdateMatching)
        ",
        condition
    );

    let query = sqlx::query(&query_str)
        .bind(matching_id)
        .bind(status.to_string())
        .bind(MIN_MEMBERS);

    let result = transaction.fetch_all(query).await.map_err(|e| {
        let err_msg = format!("Error(UpdateMatchingStatus {}): {:?}", matching_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("MatchingStatus".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let ids = result.iter().map(|r| r.get("user_id")).collect();
    Ok(ids)
}
