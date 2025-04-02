use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::push::{dto::req::NewPushToken, usecase::PushUsecase},
    middleware::auth::AuthInfo,
};

pub async fn create_push_token<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_push_token): Json<NewPushToken>,
) -> impl IntoResponse
where
    T: PushUsecase,
{
    tracing::debug!("CALL: Create PushToken");
    tracing::info!("Create PushToken : {}", new_push_token.get_device_key());

    match usecase
        .create_push_token(auth_info.get_user_id(), &new_push_token)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 푸쉬토큰 생성 완료", "push_token_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
