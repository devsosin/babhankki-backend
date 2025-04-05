use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::chat::entity::ChatMessage, global::errors::CustomError};

pub async fn get_messages(
    pool: &PgPool,
    chatroom_id: i32,
) -> Result<Vec<ChatMessage>, Arc<CustomError>> {
    // 유저 권한 체크?
    let rows = sqlx::query_as::<_, ChatMessage>(
        "SELECT * FROM tb_message WHERE chatroom_id=$1 ORDER BY -id",
    )
    .bind(chatroom_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetMessages): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("Message".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
