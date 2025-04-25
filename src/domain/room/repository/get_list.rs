use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::RoomResult;

pub async fn get_rooms(pool: &PgPool) -> Result<Vec<RoomResult>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, RoomResult>(
        "
        SELECT r.*,
            COALESCE(json_agg(c) FILTER (WHERE c IS NOT NULL), '[]'::json) as contents
        FROM tb_room r
            LEFT JOIN tb_room_content rc ON r.id = rc.room_id
            LEFT JOIN tb_content c ON c.id = rc.content_id
        WHERE r.created_at::date >= CURRENT_DATE
        GROUP BY r.id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetRooms): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("Rooms".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
