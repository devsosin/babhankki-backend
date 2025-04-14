use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::banner::{dto::request::NewBanner, usecase::BannerUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn create_banner<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_banner): Json<NewBanner>,
) -> impl IntoResponse
where
    T: BannerUsecase,
{
    tracing::debug!("CALL: Create Banner");
    tracing::info!("Create Banner : {}", new_banner.get_image_key());

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_banner(&new_banner).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 배너 생성 완료", "banner_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
