use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::matching::entity::Matching, global::errors::CustomError};

pub async fn get_matchings(
    pool: &PgPool,
    user_id: i64,
    month: i32,
) -> Result<Vec<Matching>, Arc<CustomError>> {
    // 매칭 대기중인것도 가져와야함..?
    let rows = sqlx::query_as::<_, Matching>(
        r#"
        SELECT * 
        FROM tb_matching m
        JOIN tb_matching_group g ON m.id = g.matching_id AND g.user_id = $1
        WHERE to_char(m.target_dt, 'MM') = $2
        "#,
    )
    .bind(user_id)
    .bind(format!("{:02}", month))
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetMatchings): {:?}", &e);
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
