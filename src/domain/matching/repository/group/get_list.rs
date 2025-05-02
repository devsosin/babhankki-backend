use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::matching::repository::entity::GroupResult, global::errors::CustomError};

pub async fn get_group_members(
    pool: &PgPool,
    user_id: i64,
    matching_id: i32,
) -> Result<Vec<GroupResult>, Arc<CustomError>> {
    // 번호 matching에서 체크
    let rows = sqlx::query_as::<_, GroupResult>(
        r#"
            WITH AuthorityCheck AS (
                SELECT id
                FROM tb_group
                WHERE user_id = $1 AND matching_id=$2
            )
            SELECT u.id AS user_id, ROW_NUMBER() OVER() AS number, u.nickname AS nickname, u.image_key AS image_key
            FROM tb_group g
                JOIN tb_user u ON g.user_id = u.id
            WHERE g.matching_id=$2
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
            // 없을경우 권한에러로 퉁침
            sqlx::Error::RowNotFound => CustomError::Unauthorized("GroupMember".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
