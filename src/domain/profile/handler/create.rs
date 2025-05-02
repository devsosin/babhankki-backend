use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::profile::{dto::request::NewProfile, usecase::ProfileUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateProfileResponse {
    user_id: i64,
}

pub async fn create_profile<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_profile): Json<NewProfile>,
) -> impl IntoResponse
where
    T: ProfileUsecase,
{
    tracing::debug!("CALL: Create Profile");
    tracing::info!("Create Profile : {}", new_profile.get_nickname());

    if let Err(e) = new_profile.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .create_profile(auth_info.get_user_id(), &new_profile)
        .await
    {
        Ok(_) => {
            let id = auth_info.get_user_id();
            tracing::info!("Created: {}", id);
            let response = CreateProfileResponse { user_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
