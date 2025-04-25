use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::room::entity::RoomContent, global::errors::CustomError};

pub async fn save_room_content(
    pool: &PgPool,
    room_content: RoomContent,
) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query(
        r#"
        INSERT INTO tb_room_content(room_id, content_id) 
            VALUES ($1, $2)
            RETURNING id
    "#,
    )
    .bind(room_content.get_room_id())
    .bind(room_content.get_content_id())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Save(RoomContent): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
