use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::room::entity::SecretHeart, global::errors::CustomError};

pub async fn get_secret_hearts(
    pool: &PgPool,
    user_id: i64,
    room_id: i32,
) -> Result<Vec<SecretHeart>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, SecretHeart>(
        "
        WITH SecretExists AS (
            SELECT s.id
            FROM tb_secret s
                JOIN tb_room r ON r.id = s.room_id AND r.id = $2
                JOIN tb_matching m ON m.id = r.matching_id
                JOIN tb_group g ON m.id = g.matching_id AND g.user_id = $1
        )
        SELECT *
        FROM tb_secret_heart
        -- 지금은 전체 목록 조회인데, 내가 받은것만 조회
        WHERE secret_id = (SELECT id FROM SecretExists)",
    )
    .bind(user_id)
    .bind(room_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetSecretHearts): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("SecretHearts".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
