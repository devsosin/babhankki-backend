use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::domain::lucky::usecase::LuckyUsecase;

pub async fn delete_lucky<T>(
    Extension(usecase): Extension<Arc<T>>,
    // Extension(user_id): Extension<i32>,
    Path(lucky_id): Path<i32>,
) -> impl IntoResponse
where
    T: LuckyUsecase,
{
    match usecase.delete_lucky(lucky_id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "성공"}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
