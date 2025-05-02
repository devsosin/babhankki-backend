use axum::{
    Json,
    response::{IntoResponse, Response},
};
use chrono::{FixedOffset, NaiveDateTime, Utc};
use hyper::StatusCode;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
pub struct DataResponse<T: Serialize> {
    timestamp: NaiveDateTime,
    data: T,
}

impl<T> DataResponse<T>
where
    T: Serialize,
{
    pub fn new(data: T) -> Self {
        const SEOUL_GMT: i32 = 9 * 60 * 60;

        Self {
            timestamp: Utc::now()
                .with_timezone(&FixedOffset::east_opt(SEOUL_GMT).unwrap())
                .naive_local(),
            data,
        }
    }

    pub fn get_data(&self) -> &T {
        &self.data
    }

    pub fn get_timestamp(&self) -> &NaiveDateTime {
        &self.timestamp
    }

    pub fn to_json(&self) -> Json<Value> {
        Json(
            json! ({"message": "성공", "data": self.get_data(), "timestamp": self.get_timestamp()}),
        )
    }
}

impl<T> IntoResponse for DataResponse<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        Json(
            json! ({"message": "성공", "data": self.get_data(), "timestamp": self.get_timestamp()}),
        )
        .into_response()
    }
}

pub fn default_response() -> DataResponse<Option<u8>> {
    DataResponse {
        timestamp: Utc::now()
            .with_timezone(&FixedOffset::east_opt(9 * 60 * 60).unwrap())
            .naive_local(),
        data: None,
    }
}

#[derive(Serialize)]
pub struct ErrorResponse {
    status_code: u16,
    timestamp: NaiveDateTime,
    error_code: String,
    error_message: String,
}

impl ErrorResponse {
    pub fn new(status_code: u16, error_code: String, error_message: String) -> Self {
        const SEOUL_GMT: i32 = 9 * 60 * 60;

        Self {
            status_code,
            timestamp: Utc::now()
                .with_timezone(&FixedOffset::east_opt(SEOUL_GMT).unwrap())
                .naive_local(),
            error_code,
            error_message,
        }
    }

    pub fn to_json(&self) -> Json<Value> {
        Json(
            json!({"error_message": self.error_message, "timestamp": self.timestamp, "error_code": self.error_code}),
        )
    }
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        (
            StatusCode::from_u16(self.status_code).unwrap(),
            self.to_json(),
        )
            .into_response()
    }
}
