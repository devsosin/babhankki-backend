use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::domain::banner::usecase::BannerUsecase;

pub async fn delete_banner<T>(
    Extension(usecase): Extension<Arc<T>>,
    // Extension(user_id): Extension<i32>,
    Path(banner_id): Path<i32>,
) -> impl IntoResponse
where
    T: BannerUsecase,
{
    match usecase.delete_banner(banner_id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "성공"}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
