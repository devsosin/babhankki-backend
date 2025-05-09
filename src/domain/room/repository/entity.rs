use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::room::dto::{
    question::response::ContentInfo, response::RoomResponse, secret::response::SecretResponse,
};

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct RoomResult {
    id: i32,
    matching_id: i32,
    numbers: Value,
    contents: Vec<String>,
}

impl RoomResult {
    fn get_numbers(&self) -> HashMap<i64, i32> {
        serde_json::from_value(self.numbers.clone()).unwrap()
    }

    pub fn get_id(&self) -> i32 {
        self.id
    }

    pub fn get_user_ids(&self) -> Vec<i64> {
        self.get_numbers().iter().map(|(k, _)| *k).collect()
    }

    pub fn to_reponse(&self) -> RoomResponse {
        RoomResponse::new(self.get_numbers(), self.contents.clone())
    }
}

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct QuestionResult {
    id: i64,
    content_id: i32,
    content_type: String,
    question: String,
}

impl QuestionResult {
    pub fn to_response(&self) -> ContentInfo {
        ContentInfo::new(self.content_id, self.question.to_string())
    }
}

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow, PartialEq, Clone)]
pub struct SecretResult {
    id: i64,
    content_id: i32,
    content_type: String,
    question: String,
}

impl SecretResult {
    pub fn to_response(&self) -> SecretResponse {
        SecretResponse::new(self.id, self.content_id, self.question.to_string())
    }
}
// impl<'r> sqlx::FromRow<'r, PgRow> for QuestionResult {
//     fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
//         let id: i64 = row.try_get("id")?;
//         let content: i32 = row.try_get("matching_id")?;
//         let numbers: String = row.try_get("numbers")?;
//         let contents_json: Value = row.try_get("contents")?;

//         let contents: Vec<Content> =
//             serde_json::from_value(contents_json).map_err(|e| sqlx::Error::Decode(Box::new(e)))?;

//         Ok(Self::new(id, matching_id, numbers, contents))
//     }
// }
