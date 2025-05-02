use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::review::{dto::question::request::NewReviewQuestion, usecase::ReviewUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateQuestionResponse {
    review_question_id: i32,
}

pub async fn create_question<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_question): Json<NewReviewQuestion>,
) -> impl IntoResponse
where
    T: ReviewUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    if let Err(e) = new_question.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase.create_question(&new_question).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateQuestionResponse {
                review_question_id: id,
            };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
