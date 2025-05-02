use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::interest::{dto::request::NewInterest, usecase::InterestUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateInterestResponse {
    interest_id: i32,
}

pub async fn create_interest<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(interest_id): Path<i32>,
    Json(new_interest): Json<NewInterest>,
) -> impl IntoResponse
where
    T: InterestUsecase,
{
    if let Err(e) = new_interest.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_interest(interest_id, &new_interest).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateInterestResponse { interest_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
