use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

#[derive(Serialize)]
struct PresignedResponse {
    presigned_urls: Vec<PresignedUrl>,
}

use crate::{
    domain::image::{
        dto::{request::NewImage, response::PresignedUrl},
        repository::ImageRepoImpl,
        usecase::{ImageUsecase, ImageUsecaseImpl},
    },
    global::{errors::CustomError, response::DataResponse},
};

pub async fn create_image(
    Extension(usecase): Extension<Arc<ImageUsecaseImpl<ImageRepoImpl>>>,
    Json(new_image): Json<NewImage>,
) -> impl IntoResponse {
    if let Err(e) = new_image.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase.create_image(&new_image).await {
        Ok(urls) => {
            let data_response = DataResponse::new(PresignedResponse {
                presigned_urls: urls,
            });
            (StatusCode::CREATED, data_response).into_response()
        }
        Err(e) => e.into_response(),
    }
}
