use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::matching::entity::MatchingGroup, global::errors::CustomError};

pub async fn get_group_members(
    pool: &PgPool,
    user_id: i64,
    matching_id: i32,
) -> Result<Vec<MatchingGroup>, Arc<CustomError>> {
    // user_entity
    let rows = sqlx::query_as::<_, MatchingGroup>(
        r#"
            WITH AuthorityCheck AS (
                SELECT id
                FROM tb_matching_group
                WHERE user_id = $1 AND matching_id=$2
            )
            SELECT u.id, u.nickname
            FROM tb_matching_group g
            JOIN tb_user u ON g.user_id = u.id
            WHERE matching_id=$2
                AND EXISTS (SELECT id FROM AuthorityCheck) = true
            "#,
    )
    .bind(user_id)
    .bind(matching_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetGroupMembers): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("GroupMembers".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
