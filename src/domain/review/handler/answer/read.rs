use std::sync::Arc;

use axum::{Extension, extract::Query, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    domain::review::{
        dto::answer::request::SearchParam, entity::ReviewAnswer, usecase::ReviewUsecase,
    },
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct ReviewAnswerResponse {
    answers: Vec<ReviewAnswer>,
}

pub async fn read_answers<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<SearchParam>,
) -> impl IntoResponse
where
    T: ReviewUsecase,
{
    if params.get_is_active().is_none() && !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.read_answers(&params.get_is_active()).await {
        Ok(result) => {
            let data_response = DataResponse::new(ReviewAnswerResponse { answers: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
