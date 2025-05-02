use std::sync::Arc;

use axum::{Extension, extract::Path, response::IntoResponse};
use hyper::StatusCode;

use crate::{
    domain::notification::usecase::NotificationUsecase, global::response::default_response,
    middleware::auth::AuthInfo,
};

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
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
