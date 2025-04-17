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
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn read_matchings_with_month<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<MatchingSearchParam>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    let params = params.0;

    if !params.is_validate() {
        return CustomError::ValidationError("month range".to_string()).into_response();
    }

    match usecase
        .read_matchings_with_month(auth_info.get_user_id(), &params.get_ym())
        .await
    {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn read_matchings<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase.read_matchings(auth_info.get_user_id()).await {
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

pub async fn read_near_matching<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase.get_nearby_matching(auth_info.get_user_id()).await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
