use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, State},
    response::IntoResponse,
};
use hyper::StatusCode;
use serde::Serialize;

use crate::{
    SharedTokenManager,
    domain::{
        matching::usecase::MatchingUsecase,
        notification::{repository::NotificationRepoImpl, usecase::NotificationUsecaseImpl},
    },
    global::response::DataResponse,
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateGroupResponse {
    group_id: i64,
}

pub async fn create_group<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
    Extension(mut token_manager): Extension<SharedTokenManager>,
    State(notification): State<Arc<NotificationUsecaseImpl<NotificationRepoImpl>>>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    let mut token_manager_guard = token_manager.lock().await;

    let fcm_access_token = token_manager_guard.get_token().await.unwrap();

    match usecase
        .create_group(
            auth_info.get_user_id(),
            matching_id,
            &notification,
            &fcm_access_token,
        )
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateGroupResponse { group_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
