use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::interest::{dto::user::request::NewUserInterests, usecase::InterestUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateUserInterestResponse {
    user_interest_id: i64,
}

pub async fn create_user_interests<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_user_interests): Json<NewUserInterests>,
) -> impl IntoResponse
where
    T: InterestUsecase,
{
    if let Err(e) = new_user_interests.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .create_user_interests(
            auth_info.get_user_id(),
            new_user_interests.get_interest_ids(),
        )
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateUserInterestResponse {
                user_interest_id: id,
            };
            let data_response = DataResponse::new(response);
            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
