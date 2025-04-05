use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::review::{dto::question::request::NewReviewQuestion, usecase::ReviewUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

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

    match usecase.create_question(&new_question).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 리뷰 질문 생성 완료", "review_question_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
