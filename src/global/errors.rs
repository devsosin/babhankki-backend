use anyhow::Error as AnyhowError;
use axum::response::{IntoResponse, Response};
use sqlx::Error as SqlxError;

use super::response::ErrorResponse;

#[derive(Debug)]
pub enum CustomError {
    NotFound(String),
    DatabaseError(SqlxError),
    ValidationError(String),
    Unauthorized(String),
    Unexpected(AnyhowError),
    Duplicated(String),
    NoFieldUpdate(String),
}

impl From<SqlxError> for CustomError {
    fn from(err: SqlxError) -> Self {
        CustomError::DatabaseError(err)
    }
}

impl From<AnyhowError> for CustomError {
    fn from(err: AnyhowError) -> Self {
        CustomError::Unexpected(err)
    }
}

impl IntoResponse for &CustomError {
    fn into_response(self) -> Response {
        let response = match self {
            CustomError::NotFound(t) => {
                ErrorResponse::new(404, "NOT_FOUND".to_string(), format!("{} not found", t))
            }

            CustomError::DatabaseError(_) => {
                ErrorResponse::new(400, "DATABASE_ERROR".to_string(), format!("Database Error"))
            }

            CustomError::ValidationError(t) => ErrorResponse::new(
                400,
                "VALIDATION_FAILED".to_string(),
                format!("{} Validation Failed", t),
            ),
            CustomError::Unauthorized(_) => ErrorResponse::new(
                401,
                "UNAUTHORIZED".to_string(),
                format!("Authorization failed"),
            ),
            CustomError::Unexpected(_) => ErrorResponse::new(
                500,
                "INTERNAL_SERVER_ERROR".to_string(),
                format!("Unexpected error occured"),
            ),
            CustomError::Duplicated(t) => {
                ErrorResponse::new(400, "DUPLICATED".to_string(), format!("Duplicated {}", t))
            }
            CustomError::NoFieldUpdate(t) => ErrorResponse::new(
                400,
                "NO_FIELD_UPDATE".to_string(),
                format!("No field to update {}", t),
            ),
        };

        response.into_response()
    }
}
