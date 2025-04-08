use chrono::{NaiveDateTime, Utc};
use serde::Serialize;

#[derive(Serialize)]
pub struct SuccessResponse<T: Serialize> {
    timestamp: NaiveDateTime,
    data: T,
}

impl<T> SuccessResponse<T>
where
    T: Serialize,
{
    pub fn new(data: T) -> Self {
        Self {
            timestamp: Utc::now().naive_local(),
            data,
        }
    }
}

#[derive(Serialize)]
pub struct ErrorResponse {
    timestamp: NaiveDateTime,
    error_code: String,
    error_message: String,
}

impl ErrorResponse {
    pub fn new(error_code: String, error_message: String) -> Self {
        Self {
            timestamp: Utc::now().naive_local(),
            error_code,
            error_message,
        }
    }
}
