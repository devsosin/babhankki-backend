use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::matching::{dto::request::NewMatching, usecase::MatchingUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn create_matching<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_matching): Json<NewMatching>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_matching(&new_matching).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 매칭 생성 완료", "matching_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
