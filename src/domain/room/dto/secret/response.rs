use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct SecretResponse {
    secret_id: i64,
    content_id: i32,
    question: String,
}

impl SecretResponse {
    pub fn new(secret_id: i64, content_id: i32, question: String) -> Self {
        Self {
            secret_id,
            content_id,
            question,
        }
    }
}
