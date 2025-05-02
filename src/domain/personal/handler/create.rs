use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::personal::{dto::request::NewPersonalTest, usecase::PersonalUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateTestResponse {
    test_id: i64,
}

pub async fn create_test<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_test): Json<NewPersonalTest>,
) -> impl IntoResponse
where
    T: PersonalUsecase,
{
    if let Err(e) = new_test.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .create_test(auth_info.get_user_id(), &new_test)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateTestResponse { test_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
