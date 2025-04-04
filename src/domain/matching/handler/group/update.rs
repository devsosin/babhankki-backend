use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{domain::matching::usecase::MatchingUsecase, middleware::auth::AuthInfo};

// 참석 확인
pub async fn update_group<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase
        .update_group(auth_info.get_user_id(), matching_id)
        .await
    {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "성공"}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
