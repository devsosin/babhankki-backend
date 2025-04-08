use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::chat::entity::ChatRoom, global::errors::CustomError};

pub async fn get_chatrooms(pool: &PgPool) -> Result<Vec<ChatRoom>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, ChatRoom>(
        "SELECT * FROM tb_chatroom WHERE created_at::date >= CURRENT_DATE",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetChatRooms): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("ChatRooms".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
