use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::domain::room::dto::response::{Content, RoomResponse};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct RoomResult {
    id: i32,
    matching_id: i32,
    numbers: String,
    contents: Vec<Content>,
}

impl RoomResult {
    pub fn new(id: i32, matching_id: i32, numbers: String, contents: Vec<Content>) -> Self {
        Self {
            id,
            matching_id,
            numbers,
            contents,
        }
    }

    fn get_numbers(&self) -> HashMap<i64, i32> {
        let json_value: Value =
            serde_json::from_str(&self.numbers).unwrap_or(Value::Object(serde_json::Map::new()));

        let mut numbers = HashMap::new();
        if let Value::Object(map) = json_value {
            for (key, value) in map {
                if let Ok(k) = key.parse::<i64>() {
                    if let Some(v) = value.as_i64() {
                        numbers.insert(k, v as i32);
                    }
                }
            }
        }

        numbers
    }

    pub fn to_reponse(&self) -> RoomResponse {
        RoomResponse::new(self.get_numbers(), self.contents.clone())
    }
}

impl<'r> sqlx::FromRow<'r, PgRow> for RoomResult {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        let id: i32 = row.try_get("id")?;
        let matching_id: i32 = row.try_get("matching_id")?;
        let numbers: String = row.try_get("numbers")?;
        let contents_json: Value = row.try_get("contents")?;

        let contents: Vec<Content> =
            serde_json::from_value(contents_json).map_err(|e| sqlx::Error::Decode(Box::new(e)))?;

        Ok(Self::new(id, matching_id, numbers, contents))
    }
}
