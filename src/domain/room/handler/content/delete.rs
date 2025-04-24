use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{domain::room::usecase::ChatUsecase, middleware::auth::AuthInfo};

pub async fn delete_message<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(message_id): Path<i64>,
) -> impl IntoResponse
where
    T: ChatUsecase,
{
    match usecase
        .delete_message(auth_info.get_user_id(), message_id)
        .await
    {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "성공"}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
