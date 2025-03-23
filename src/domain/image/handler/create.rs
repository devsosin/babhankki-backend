use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::image::{
        dto::req::NewImage, usecase::create::CreateImageUsecase, utils::validator::is_valid,
    },
    global::errors::CustomError,
};

pub async fn create_image<T>(
    Extension(usecase): Extension<T>,
    Json(image): Json<NewImage>,
) -> impl IntoResponse
where
    T: CreateImageUsecase,
{
    if image.get_file_name().is_empty() {
        return CustomError::ValidationError("Image Empty".to_string()).into_response();
    }
    if !is_valid(image.get_file_name()) {
        return CustomError::ValidationError("Image Valid".to_string()).into_response();
    }

    match usecase.create_image(image).await {
        Ok(url) => (StatusCode::CREATED, Json(json!({"data": url}))).into_response(),
        Err(e) => e.into_response(),
    }
}
