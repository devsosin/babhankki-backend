use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, State},
    response::IntoResponse,
};
use hyper::StatusCode;

use crate::{
    domain::{
        notification::{repository::NotificationRepoImpl, usecase::NotificationUsecaseImpl},
        room::usecase::RoomUsecase,
    },
    global::{errors::CustomError, response::default_response},
    middleware::auth::AuthInfo,
};

pub async fn send_secret_heart<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(secret_heart_id): Path<i64>,
    State(notification): State<Arc<NotificationUsecaseImpl<NotificationRepoImpl>>>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase
        .send_secret_heart(secret_heart_id, &notification)
        .await
    {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn send_no_heart<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(user_id): Path<i64>,
    State(notification): State<Arc<NotificationUsecaseImpl<NotificationRepoImpl>>>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.send_no_heart(user_id, &notification).await {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
