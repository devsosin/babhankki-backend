use std::sync::Arc;

use sqlx::PgPool;

use crate::global::errors::CustomError;

use super::entity::RoomResult;

pub async fn save_content_rooms(pool: &PgPool) -> Result<Vec<RoomResult>, Arc<CustomError>> {
    let result = sqlx::query_as::<_, RoomResult>(
        r#"INSERT INTO tb_room (matching_id, numbers, contents)
            SELECT matching_id, json_object_agg(user_id, row_num), '{selso}'
            FROM (
                SELECT 
                    m.id AS matching_id,
                    g.user_id,
                    ROW_NUMBER() OVER (PARTITION BY m.id ORDER BY g.id) AS row_num
                FROM 
                    tb_matching m
                    LEFT JOIN tb_room r ON m.id = r.matching_id
                    LEFT JOIN tb_group g ON m.id = g.matching_id
                WHERE 
                    r.id IS NULL
                    AND g.user_id IS NOT NULL
            ) AS numbered_users
            GROUP BY matching_id
            HAVING COUNT(row_num) > 4 -- 5명 이상인 매칭만 컨텐츠룸 생성
            RETURNING *;
    "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveContentRooms): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            // 생성할 매칭이 없음
            sqlx::Error::RowNotFound => CustomError::ValidationError("NoMatching".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if result.len() == 0 {
        return Err(Arc::new(CustomError::ValidationError(
            "NoMatching".to_string(),
        )));
    }

    Ok(result)
}
