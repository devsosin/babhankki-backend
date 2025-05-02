use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::content::{dto::request::NewContent, usecase::ContentUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateContentResponse {
    content_id: i32,
}

pub async fn create_content<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_content): Json<NewContent>,
) -> impl IntoResponse
where
    T: ContentUsecase,
{
    tracing::debug!("CALL: Create Content");
    tracing::info!("Create Content : {}", new_content.get_question());

    if let Err(e) = new_content.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_content(&new_content).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateContentResponse { content_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
