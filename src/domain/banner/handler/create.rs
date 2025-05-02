use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::banner::{dto::request::NewBanner, usecase::BannerUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateBannerResponse {
    banner_id: i32,
}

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

    if let Err(e) = new_banner.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_banner(&new_banner).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateBannerResponse { banner_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
