use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::room::{dto::message::request::NewMessage, usecase::ChatUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn create_message<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(chatroom_id): Path<i32>,
    Json(new_message): Json<NewMessage>,
) -> impl IntoResponse
where
    T: ChatUsecase,
{
    if !new_message.get_msg_type().to_lowercase().eq("message") && !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase
        .create_message(auth_info.get_user_id(), chatroom_id, &new_message)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 메시지 생성 완료", "message_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
