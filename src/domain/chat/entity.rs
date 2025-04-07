use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct ChatRoom {
    id: Option<i32>,
    matching_id: i32,
    created_at: Option<NaiveDateTime>,
}

impl ChatRoom {
    pub fn new(matching_id: i32) -> Self {
        Self {
            id: None,
            matching_id,
            created_at: None,
        }
    }

    pub fn get_matching_id(&self) -> i32 {
        self.matching_id
    }
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct ChatMessage {
    id: Option<i32>,
    chatroom_id: i32,
    user_id: i64,
    msg_type: String,
    content: String,
    created_at: Option<NaiveDateTime>,
}

pub enum MessageType {
    FORTUNE, // 포츈쿠키
    TELLING, // 운세
    MESSAGE, // 메시지
}

impl ChatMessage {
    pub fn new(chatroom_id: i32, user_id: i64, msg_type: String, content: String) -> Self {
        Self {
            id: None,
            chatroom_id,
            user_id,
            msg_type,
            content,
            created_at: None,
        }
    }

    pub fn get_chatroom_id(&self) -> i32 {
        self.chatroom_id
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_msg_type(&self) -> &str {
        &self.msg_type
    }

    pub fn get_content(&self) -> &str {
        &self.content
    }
}
