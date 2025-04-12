use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::profile::{dto::request::NewProfile, usecase::ProfileUsecase},
    middleware::auth::AuthInfo,
};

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

    match usecase
        .create_profile(auth_info.get_user_id(), &new_profile)
        .await
    {
        Ok(_) => {
            tracing::info!("Created: {}", auth_info.get_user_id());
            (
                StatusCode::CREATED,
                Json(
                    json!({"message": "신규 프로필 생성 완료", "user_id": auth_info.get_user_id()}),
                ),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
