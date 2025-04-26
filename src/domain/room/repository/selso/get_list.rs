use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::room::dto::message::response::MessageResponse, global::errors::CustomError};

pub async fn get_messages(
    pool: &PgPool,
    user_id: i64,
    chatroom_id: i32,
) -> Result<Vec<MessageResponse>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, MessageResponse>(
        "
        WITH AuthorityCheck AS (
            SELECT c.id AS chatroom_id
            FROM tb_chatroom c
                JOIN tb_matching m ON m.id = c.matching_id
                JOIN tb_group g ON m.id = g.matching_id
                JOIN tb_user u ON g.user_id = u.id
            WHERE c.id = $2 AND (u.is_admin=true OR g.user_id = $1)
                AND c.created_at::date >= CURRENT_DATE
        )
        SELECT m.id AS message_id, m.msg_type AS msg_type, m.content AS content, m.created_at AS created_at, 
            u.nickname AS nickname, p.image_key AS image_key
        FROM tb_message m
            JOIN tb_chatroom c ON c.id = m.chatroom_id AND c.id = $2
            JOIN tb_user u WHERE u.id = m.user_id
            JOIN tb_profile p WHERE p.user_id = u.id
        WHERE EXISTS (SELECT 1 FROM AuthorityCheck) = true
        ORDER BY -id",
    )
    .bind(user_id)
    .bind(chatroom_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetMessages): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Unauthorized("MessageRole".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}
