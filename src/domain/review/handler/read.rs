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
    domain::review::{dto::request::SearchParam, entity::Review, usecase::ReviewUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct ReviewResponse {
    reviews: Vec<Review>,
}

pub async fn read_reviews<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<SearchParam>,
) -> impl IntoResponse
where
    T: ReviewUsecase,
{
    let search_param = params.0;
    if let Err(e) = search_param.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .read_reviews(
            auth_info.get_user_id(),
            search_param.get_page(),
            search_param.get_size(),
        )
        .await
    {
        Ok(result) => {
            let data_response = DataResponse::new(ReviewResponse { reviews: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn read_review<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(review_id): Path<i64>,
) -> impl IntoResponse
where
    T: ReviewUsecase,
{
    match usecase
        .read_review(auth_info.get_user_id(), review_id)
        .await
    {
        Ok(result) => {
            let data_response = DataResponse::new(result);
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
