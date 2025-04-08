use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct MessageResponse {
    message_id: i64,
    msg_type: String,
    content: String,
    created_at: NaiveDateTime,
    nickname: String,
    image_key: String,
}
