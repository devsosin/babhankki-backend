use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::room::usecase::RoomUsecase, global::errors::CustomError, middleware::auth::AuthInfo,
};

pub async fn read_secret<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(room_id): Path<i32>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase.read_secret(auth_info.get_user_id(), room_id).await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn read_secret_hearts<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(room_id): Path<i32>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .read_secret_hearts(auth_info.get_user_id(), room_id)
        .await
    {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn read_unsend_secrets<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }
    // secret_id, secret_heart_id

    match usecase.read_unsend_secrets().await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn read_no_hearts_secrets<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }
    // secret_id, secret_heart_id

    match usecase.read_no_hearts_secrets().await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
