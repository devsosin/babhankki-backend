use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::domain::restaurant::usecase::RestaurantUsecase;

pub async fn read_restaurants<T>(
    Extension(usecase): Extension<Arc<T>>,
    // Extension(user_id): Extension<i64>,
) -> impl IntoResponse
where
    T: RestaurantUsecase,
{
    match usecase.read_restaurants().await {
        Ok(result) => (StatusCode::OK, Json(json!(result))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
