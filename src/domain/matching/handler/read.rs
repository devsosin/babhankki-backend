use std::sync::Arc;

use axum::{
    Extension, Json,
    extract::{Path, Query},
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;

use crate::{
    domain::matching::{dto::request::MatchingSearchParam, usecase::MatchingUsecase},
    middleware::auth::AuthInfo,
};

pub async fn read_matchings<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<MatchingSearchParam>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    let params = params.0;

    match usecase
        .read_matchings(auth_info.get_user_id(), params.get_month())
        .await
    {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn read_matching<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase
        .read_matching(auth_info.get_user_id(), matching_id)
        .await
    {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
