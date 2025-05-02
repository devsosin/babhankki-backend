use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::room::{dto::secret::request::NewSecretHeart, usecase::RoomUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateSecretHeartResponse {
    secret_heart_id: i64,
}

pub async fn create_secret_heart<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path((room_id, secret_id)): Path<(i32, i64)>,
    Json(new_secret_heart): Json<NewSecretHeart>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if let Err(e) = new_secret_heart.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    if auth_info.get_user_id() == new_secret_heart.get_target_id() {
        return CustomError::ValidationError("Self Secret".to_string()).into_response();
    }

    match usecase
        .create_secret_heart(
            auth_info.get_user_id(),
            room_id,
            secret_id,
            &new_secret_heart,
        )
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateSecretHeartResponse {
                secret_heart_id: id,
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
