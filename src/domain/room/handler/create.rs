use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::room::usecase::RoomUsecase, global::errors::CustomError, middleware::auth::AuthInfo,
};

pub async fn create_content_rooms<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_rooms().await {
        Ok(ids) => {
            let target_ids = ids
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<String>>()
                .join(", ");

            tracing::info!("Created: {}", &target_ids);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 컨텐츠룸 생성 완료", "room_ids": target_ids})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}

// multi create room_contents
