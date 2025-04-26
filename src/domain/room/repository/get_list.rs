use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::RoomResult;

pub async fn get_rooms(pool: &PgPool) -> Result<Vec<RoomResult>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, RoomResult>(
        "SELECT * FROM tb_room WHERE created_at::date >= CURRENT_DATE",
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
