use std::sync::Arc;

use axum::{Extension, Json, extract::Query, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::matching::{dto::queue::request::QueueSearchParam, usecase::MatchingUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn read_queues<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<QueueSearchParam>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    let params = params.0;

    match usecase.read_queues(params.get_target_dt().clone()).await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
