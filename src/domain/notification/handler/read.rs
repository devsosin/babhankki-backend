use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{domain::notification::usecase::NotificationUsecase, middleware::auth::AuthInfo};

pub async fn read_notifications<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: NotificationUsecase,
{
    match usecase.read_notifications(auth_info.get_user_id()).await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
