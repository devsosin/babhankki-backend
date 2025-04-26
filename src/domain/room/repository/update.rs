use std::sync::Arc;

use sqlx::{Executor, Postgres, Transaction};

use crate::global::errors::CustomError;

pub async fn update_content_room(
    transaction: &mut Transaction<'_, Postgres>,
    room_id: i32,
    content_type: &str,
) -> Result<(), Arc<CustomError>> {
    tracing::info!("UpdateContentRoom: {:?}", content_type);
    let query =
        sqlx::query(r#"UPDATE tb_room SET contents = array_append(contents, $2) WHERE id = $1"#)
            .bind(room_id)
            .bind(content_type);

    transaction.execute(query).await.map_err(|e| {
        let err_msg = format!("Error(UpdateContentRoom): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("NoRoom".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    Ok(())
}
