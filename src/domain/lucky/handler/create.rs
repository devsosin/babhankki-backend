use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use chrono::Utc;
use serde_json::json;

use crate::{
    domain::lucky::{dto::request::NewLucky, usecase::LuckyUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn create_lucky<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_lucky): Json<NewLucky>,
) -> impl IntoResponse
where
    T: LuckyUsecase,
{
    tracing::debug!("CALL: Create Lucky");
    tracing::info!("Create Lucky : {}", new_lucky.get_content());

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_lucky(&new_lucky).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 운세 생성 완료", "lucky_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}

pub async fn allocate_lucky<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: LuckyUsecase,
{
    tracing::debug!("CALL: Create Today Lucky");
    tracing::info!("Create Today Lucky : {}", Utc::now());

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.allocate_lucky().await {
        Ok(ids) => {
            let str_ids = ids
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<String>>()
                .join(",");
            tracing::info!("Created: {}", str_ids);
            (
                StatusCode::CREATED,
                Json(json!({"message": "운세 할당 완료", "user_lucky_ids": str_ids})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
