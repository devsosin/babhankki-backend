use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::chat::usecase::ChatUsecase, global::errors::CustomError, middleware::auth::AuthInfo,
};

pub async fn create_chatrooms<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: ChatUsecase,
{
    tracing::debug!("CALL: Create Chatrooms");
    tracing::info!("Create Chatrooms");

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_chatrooms().await {
        Ok(ids) => {
            let target_ids = ids
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<String>>()
                .join(", ");

            tracing::info!("Created: {}", &target_ids);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 채팅방들 생성 완료", "chatroom_ids": target_ids})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
