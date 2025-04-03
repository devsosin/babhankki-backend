use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{domain::profile::usecase::ProfileUsecase, middleware::auth::AuthInfo};

pub async fn read_profile<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: ProfileUsecase,
{
    match usecase.read_profile(auth_info.get_user_id()).await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
