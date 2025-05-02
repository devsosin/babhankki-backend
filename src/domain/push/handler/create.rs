use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::push::{dto::request::NewPushToken, usecase::PushUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreatePushTokenResponse {
    push_token_id: i64,
}

pub async fn create_push_token<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_push_token): Json<NewPushToken>,
) -> impl IntoResponse
where
    T: PushUsecase,
{
    tracing::debug!("CALL: Create PushToken");
    tracing::info!("Create PushToken : {}", new_push_token.get_device_key());

    if let Err(e) = new_push_token.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .create_push_token(auth_info.get_user_id(), &new_push_token)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreatePushTokenResponse { push_token_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
