use serde::{Deserialize, Serialize};

use crate::domain::interest::dto::response::{Interest, InterestResponse};
use serde_json::Value;
use sqlx::{Row, postgres::PgRow};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct InterestResult {
    category_id: i32,
    category_name: String,
    interests: Vec<Interest>,
}

impl InterestResult {
    pub fn new(category_id: i32, category_name: String, interests: Vec<Interest>) -> Self {
        Self {
            category_id,
            category_name,
            interests,
        }
    }
    pub fn get_category_id(&self) -> i32 {
        self.category_id
    }

    pub fn get_category_name(&self) -> &str {
        &self.category_name
    }

    pub fn to_response(&self) -> InterestResponse {
        InterestResponse::new(
            self.category_id,
            self.category_name.to_string(),
            self.interests.to_owned(),
        )
    }
}

impl<'r> sqlx::FromRow<'r, PgRow> for InterestResult {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        let category_id: i32 = row.try_get("category_id")?;
        let category_name: String = row.try_get("category_name")?;
        let interests_json: Value = row.try_get("interests")?;

        let interests: Vec<Interest> =
            serde_json::from_value(interests_json).map_err(|e| sqlx::Error::Decode(Box::new(e)))?;

        Ok(Self::new(category_id, category_name, interests))
    }
}
