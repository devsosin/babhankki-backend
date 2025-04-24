use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::room::usecase::RoomUsecase, global::errors::CustomError, middleware::auth::AuthInfo,
};

pub async fn create_content_rooms<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    // matching_id, room contents 전달, (룸 컨텐츠는 1시간마다 전달?)
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_rooms().await {
        Ok(id) => {
            // let target_ids = ids
            //     .iter()
            //     .map(|i| i.to_string())
            //     .collect::<Vec<String>>()
            //     .join(", ");

            tracing::info!("Created: {}", &id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 채팅방들 생성 완료", "chatroom_ids": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
