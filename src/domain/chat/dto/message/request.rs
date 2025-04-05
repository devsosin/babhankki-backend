use serde::{Deserialize, Serialize};

use crate::domain::chat::entity::ChatMessage;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewMessage {
    msg_type: String,
    content: String,
}

impl NewMessage {
    pub fn new(msg_type: String, content: String) -> Self {
        Self { msg_type, content }
    }

    // 관리자가 아닌경우 MessageType Message만
    pub fn to_entity(&self, chatroom_id: i32, user_id: i64) -> ChatMessage {
        ChatMessage::new(
            chatroom_id,
            user_id,
            self.msg_type.to_string(),
            self.content.to_string(),
        )
    }

    pub fn get_msg_type(&self) -> &str {
        &self.msg_type
    }
}
