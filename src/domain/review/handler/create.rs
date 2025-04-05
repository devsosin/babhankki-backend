use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::review::{dto::request::NewReview, usecase::ReviewUsecase},
    middleware::auth::AuthInfo,
};

pub async fn create_review<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
    Json(new_review): Json<NewReview>,
) -> impl IntoResponse
where
    T: ReviewUsecase,
{
    match usecase
        .create_review(auth_info.get_user_id(), matching_id, &new_review)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 리뷰 생성 완료", "review_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
