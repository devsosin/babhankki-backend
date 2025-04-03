use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{domain::notification::usecase::NotificationUsecase, middleware::auth::AuthInfo};

// 사용여부 변경
pub async fn update_notification<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(notification_id): Path<i64>,
) -> impl IntoResponse
where
    T: NotificationUsecase,
{
    match usecase
        .update_notification(auth_info.get_user_id(), notification_id)
        .await
    {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "성공"}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
