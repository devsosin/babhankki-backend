use std::sync::Arc;

use sqlx::{Executor, Postgres, Transaction};

use crate::{domain::matching::entity::MatchingStatus, global::errors::CustomError};

const MIN_MEMBERS: i32 = 5;

pub async fn update_matching(
    transaction: &mut Transaction<'_, Postgres>,
    matching_id: i32,
    status: MatchingStatus,
) -> Result<(), Arc<CustomError>> {
    let condition = match &status {
        MatchingStatus::WAIT => "AND cnt < $3",
        MatchingStatus::CONFIRM => "AND cnt >= $3",
        _ => "",
    };

    let query_str = format!(
        r"
    WITH MemberCheck AS (
        SELECT COUNT(*) AS cnt
        FROM tb_matching m
            JOIN tb_group g ON m.id = g.matching_id AND m.id = $1
    )
    UPDATE tb_matching SET status = $2
    WHERE id = $1 {}
    RETURNING id
",
        condition
    );

    let query = sqlx::query(&query_str)
        .bind(matching_id)
        .bind(status.to_string())
        .bind(MIN_MEMBERS);

    transaction.fetch_one(query).await.map_err(|e| {
        let err_msg = format!("Error(UpdateMatchingStatus {}): {:?}", matching_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("MatchingStatus".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(())
}
