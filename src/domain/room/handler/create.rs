use std::sync::Arc;

use axum::{Extension, extract::State, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    SharedTokenManager,
    domain::{
        notification::{repository::NotificationRepoImpl, usecase::NotificationUsecaseImpl},
        room::usecase::RoomUsecase,
    },
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateRoomesponse {
    room_ids: Vec<i32>,
}

pub async fn create_content_rooms<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Extension(mut token_manager): Extension<SharedTokenManager>,
    State(notification): State<Arc<NotificationUsecaseImpl<NotificationRepoImpl>>>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }
    let mut token_manager_guard = token_manager.lock().await;
    let fcm_access_token = token_manager_guard.get_token().await.unwrap();

    match usecase.create_rooms(&notification, &fcm_access_token).await {
        Ok(ids) => {
            let target_ids = ids
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<String>>()
                .join(", ");

            tracing::info!("Created: {}", &target_ids);
            let response = CreateRoomesponse { room_ids: ids };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
