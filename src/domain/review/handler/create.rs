use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::review::{dto::request::NewReview, usecase::ReviewUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateReviewResponse {
    review_id: i64,
}

pub async fn create_review<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
    Json(new_review): Json<NewReview>,
) -> impl IntoResponse
where
    T: ReviewUsecase,
{
    if let Err(e) = new_review.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .create_review(auth_info.get_user_id(), matching_id, &new_review)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateReviewResponse { review_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
