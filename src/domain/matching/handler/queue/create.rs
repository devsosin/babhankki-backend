use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::matching::{dto::queue::request::NewMatchingQueue, usecase::MatchingUsecase},
    middleware::auth::AuthInfo,
};

pub async fn create_queue<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(queue): Json<NewMatchingQueue>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase.create_queue(auth_info.get_user_id(), &queue).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 대기열 생성 완료", "queue_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
