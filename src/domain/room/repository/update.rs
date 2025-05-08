use std::sync::Arc;

use sqlx::{Executor, Postgres, Row, Transaction};

use crate::global::errors::CustomError;

pub async fn update_content_room(
    transaction: &mut Transaction<'_, Postgres>,
    room_id: i32,
    content_type: &str,
) -> Result<Vec<i64>, Arc<CustomError>> {
    tracing::info!("UpdateContentRoom: {:?}", content_type);
    let query = sqlx::query(
        r#"
        WITH UpdateContentRoom AS (
            UPDATE tb_room SET contents = array_append(contents, $2) WHERE id = $1
        )
        SELECT g.user_id
        FROM tb_room r
            JOIN tb_group g ON g.matching_id = r.matching_id
        WHERE r.id = $1
        "#,
    )
    .bind(room_id)
    .bind(content_type);

    let rows = transaction.fetch_all(query).await.map_err(|e| {
        let err_msg = format!("Error(UpdateContentRoom): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("NoRoom".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let user_ids = rows.iter().map(|r| r.get("user_id")).collect();
    Ok(user_ids)
}
