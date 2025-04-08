use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct GroupMemberResponse {
    user_id: i64,
    nickname: String,
    image_key: String,
}

impl GroupMemberResponse {
    pub fn new(user_id: i64, nickname: String, image_key: String) -> Self {
        Self {
            user_id,
            nickname,
            image_key,
        }
    }
}
