use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{domain::matching::usecase::MatchingUsecase, middleware::auth::AuthInfo};

// 그룹원 조회
pub async fn read_group_members<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase
        .get_group_members(auth_info.get_user_id(), matching_id)
        .await
    {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
