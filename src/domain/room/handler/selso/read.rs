use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{domain::room::usecase::ChatUsecase, middleware::auth::AuthInfo};

pub async fn read_messages<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(chatroom_id): Path<i32>,
) -> impl IntoResponse
where
    T: ChatUsecase,
{
    match usecase
        .read_messages(auth_info.get_user_id(), chatroom_id)
        .await
    {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
