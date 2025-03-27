use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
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
