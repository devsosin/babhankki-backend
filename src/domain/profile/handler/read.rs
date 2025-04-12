use std::sync::Arc;

use axum::{Extension, Json, extract::Query, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::profile::{dto::request::NicknameCheckParam, usecase::ProfileUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn read_profile<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: ProfileUsecase,
{
    match usecase.read_profile(auth_info.get_user_id()).await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn check_nickname<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<NicknameCheckParam>,
) -> impl IntoResponse
where
    T: ProfileUsecase,
{
    let params = params.0;
    let nickname = params.get_nickname();
    if nickname.eq("") {
        return CustomError::ValidationError("Nickname".to_string()).into_response();
    }

    match usecase.check_nickname(nickname).await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
