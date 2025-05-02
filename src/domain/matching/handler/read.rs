use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, Query},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::matching::{
        dto::{request::MatchingSearchParam, response::MatchingResponse},
        usecase::MatchingUsecase,
    },
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct MatchingListResponse {
    matchings: Vec<MatchingResponse>,
}

// 캘린더 - 매칭 목록 조회
pub async fn read_matchings_with_month<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<MatchingSearchParam>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    let params = params.0;

    if let Err(e) = params.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .read_matchings_with_month(auth_info.get_user_id(), &params.get_ym())
        .await
    {
        Ok(result) => {
            let data_response = DataResponse::new(MatchingListResponse { matchings: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}

// 미팅 - 매칭 목록 조회
pub async fn read_matchings<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase.read_matchings(auth_info.get_user_id()).await {
        Ok(result) => {
            let data_response = DataResponse::new(MatchingListResponse { matchings: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}

// 매칭 상세조회 - 매칭 멤버 상황 조회 (mbti, 성향, 관심사 등등)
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
        Ok(result) => (StatusCode::OK, DataResponse::new(result)).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

// 가장 가까운 매칭 조회
pub async fn read_near_matching<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase.get_nearby_matching(auth_info.get_user_id()).await {
        Ok(result) => (StatusCode::OK, DataResponse::new(result)).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
