use std::sync::Arc;

use axum::{Extension, extract::State, response::IntoResponse};
use hyper::StatusCode;

use crate::{
    SharedTokenManager,
    domain::{
        matching::usecase::MatchingUsecase,
        notification::{repository::NotificationRepoImpl, usecase::NotificationUsecaseImpl},
    },
    global::{errors::CustomError, response::default_response},
    middleware::auth::AuthInfo,
};

pub async fn finish_matching<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Extension(mut token_manager): Extension<SharedTokenManager>,
    State(notification): State<Arc<NotificationUsecaseImpl<NotificationRepoImpl>>>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    let mut token_manager_guard = token_manager.lock().await;
    let fcm_access_token = token_manager_guard.get_token().await.unwrap();

    match usecase
        .finish_matching(&notification, &fcm_access_token)
        .await
    {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
