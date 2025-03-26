use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::domain::banner::usecase::BannerUsecase;

pub async fn read_banners<T>(
    Extension(usecase): Extension<Arc<T>>,
    // Extension(user_id): Extension<i64>,
) -> impl IntoResponse
where
    T: BannerUsecase,
{
    match usecase.read_banners().await {
        Ok(result) => (StatusCode::OK, Json(json!(result))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
