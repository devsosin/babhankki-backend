use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::global::errors::CustomError;

pub async fn save_chatrooms(pool: &PgPool) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_chatroom (matching_id)
            SELECT m.id
            FROM tb_matching m
                LEFT JOIN tb_chatroom as c ON m.id = c.matching_id
            WHERE c.id IS NULL
            RETURNING id;
    ",
    )
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveChatRoom): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            // 생성할 매칭이 없음
            sqlx::Error::RowNotFound => CustomError::ValidationError("NoMatching".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let ids = result.get("id");
    Ok(ids)
}
