use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::RoomResult;

pub async fn get_room_by_id(
    pool: &PgPool,
    user_id: i64,
    room_id: i32,
) -> Result<RoomResult, Arc<CustomError>> {
    let row = sqlx::query_as::<_, RoomResult>(
        "
        SELECT r.*
        FROM tb_room r
            JOIN tb_matching m ON m.id = r.matching_id
            JOIN tb_group g ON m.id = g.matching_id AND g.user_id = $1
        WHERE r.id = $2 AND r.created_at::date >= CURRENT_DATE
        GROUP BY r.id",
    )
    .bind(user_id)
    .bind(room_id)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetRoom): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("Room".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(row)
}
