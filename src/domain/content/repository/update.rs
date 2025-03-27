use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::UpdateResult, errors::CustomError};

pub async fn update_content(pool: &PgPool, content_id: i32) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, UpdateResult>(
        r"
        WITH ContentExists AS (
            SELECT id, is_active
            FROM tb_content
            WHERE id = $1
        ),
        UpdateContent AS (
            UPDATE tb_content SET is_active = NOT is_active
            WHERE id = $1 
            RETURNING id
        )
        SELECT 
            EXISTS (SELECT 1 FROM ContentExists) AS is_exist,
            true AS is_authorized,
            false AS is_duplicated,
            (SELECT COUNT(*) FROM UpdateContent) AS update_count;
    ",
    )
    .bind(content_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(UpdateContent {}): {:?}", content_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("Content".to_string())));
    }

    Ok(())
}
