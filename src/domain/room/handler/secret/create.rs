use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::room::{dto::secret::request::NewSecretHeart, usecase::RoomUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn create_secret_heart<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path((room_id, secret_id)): Path<(i32, i64)>,
    Json(new_secret_heart): Json<NewSecretHeart>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if auth_info.get_user_id() == new_secret_heart.get_target_id() {
        return CustomError::ValidationError(
            "자기 자신에게 비밀 속마음을 보낼 수 없습니다.".to_string(),
        )
        .into_response();
    }

    match usecase
        .create_secret_heart(
            auth_info.get_user_id(),
            room_id,
            secret_id,
            &new_secret_heart,
        )
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 비밀 속마음 생성 완료", "secret_heart_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
