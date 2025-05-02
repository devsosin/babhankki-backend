use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;

use crate::{
    domain::profile::{dto::request::EditProfile, usecase::ProfileUsecase},
    global::response::default_response,
    middleware::auth::AuthInfo,
};

pub async fn update_profile<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(edit_profile): Json<EditProfile>,
) -> impl IntoResponse
where
    T: ProfileUsecase,
{
    match usecase
        .update_profile(auth_info.get_user_id(), edit_profile)
        .await
    {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
