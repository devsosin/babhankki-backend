use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

#[derive(Serialize)]
struct CreateMatchingResponse {
    matching_id: i32,
}

use crate::{
    domain::matching::{dto::request::NewMatching, usecase::MatchingUsecase},
    global::{errors::CustomError, response::DataResponse},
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

    if let Err(e) = new_matching.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase.create_matching(&new_matching).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateMatchingResponse { matching_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
