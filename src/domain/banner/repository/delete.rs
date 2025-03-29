use std::sync::Arc;

use sqlx::PgPool;

use crate::global::{constants::DeleteResult, errors::CustomError};

pub async fn delete_banner(pool: &PgPool, banner_id: i32) -> Result<(), Arc<CustomError>> {
    let result = sqlx::query_as::<_, DeleteResult>(
        r"
        WITH DeleteBanner AS (
            DELETE FROM tb_banner
            WHERE id = $1
            RETURNING id
        )
        SELECT 
            true AS is_exist,
            true AS is_authorized,
            (SELECT COUNT(*) FROM DeleteBanner) AS delete_count
        ",
    )
    .bind(banner_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(DeleteBanner {}): {:?}", banner_id, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Box::new(err)
    })?;

    // admin 권한 체크는 middleware에서
    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("Banner".to_string())));
    } else if !result.get_authorized() {
        return Err(Arc::new(CustomError::Unauthorized("NotAdmin".to_string())));
    }

    Ok(())
}
