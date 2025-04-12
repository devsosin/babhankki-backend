use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct GroupMemberResponse {
    user_id: i64,
    number: i32,
    nickname: String,
    image_key: String,
}

impl GroupMemberResponse {
    pub fn new(user_id: i64, number: i32, nickname: String, image_key: String) -> Self {
        Self {
            user_id,
            number,
            nickname,
            image_key,
        }
    }
}
