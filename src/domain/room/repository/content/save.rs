use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::room::entity::ChatMessage, global::errors::CustomError};

#[derive(Debug, sqlx::FromRow)]
struct InsertMessage {
    is_authorized: bool,
    message_id: Option<i64>,
}

impl InsertMessage {
    pub fn get_authorized(&self) -> bool {
        self.is_authorized
    }
    pub fn get_message_id(&self) -> Option<i64> {
        self.message_id
    }
}

pub async fn save_message(pool: &PgPool, message: ChatMessage) -> Result<i64, Arc<CustomError>> {
    let result = sqlx::query_as::<_, InsertMessage>(
        r#"
        WITH AuthorityCheck AS (
            SELECT c.id AS chatroom_id
            FROM tb_chatroom c
            JOIN tb_matching m ON m.id = c.matching_id
            JOIN tb_group g ON m.id = g.matching_id
            JOIN tb_user u ON g.user_id = u.id
            -- 관리자 여부 체크
            WHERE u.is_admin=true OR (m.id = $2 AND g.user_id = $1)
        ),
        InsertMessage AS (
            INSERT INTO tb_message(chatroom_id, user_id, msg_type, content) 
                SELECT chatroom_id, $1, $2, $3
                FROM AuthorityCheck
            RETURNING id
        )
        SELECT 
            (SELECT id FROM InsertMessage) AS message_id,
            EXISTS (SELECT 1 FROM AuthorityCheck) AS is_authorized;
    "#,
    )
    .bind(message.get_user_id())
    .bind(message.get_chatroom_id())
    .bind(message.get_msg_type())
    .bind(message.get_content())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Save(Message): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    if !result.get_authorized() {
        return Err(Arc::new(CustomError::Unauthorized(
            "MessageRole".to_string(),
        )));
    }

    Ok(result.get_message_id().unwrap())
}
