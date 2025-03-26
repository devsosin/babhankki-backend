use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::domain::content::usecase::ContentUsecase;

pub async fn read_contents<T>(
    Extension(usecase): Extension<Arc<T>>,
    // Extension(user_id): Extension<i64>,
) -> impl IntoResponse
where
    T: ContentUsecase,
{
    match usecase.read_contents().await {
        Ok(result) => (StatusCode::OK, Json(json!(result))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
