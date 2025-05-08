use std::sync::Arc;

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::{
    SharedTokenManager,
    domain::{
        notification::{repository::NotificationRepoImpl, usecase::NotificationUsecaseImpl},
        room::{dto::request::UpdateRoomRequest, usecase::RoomUsecase},
    },
    global::{errors::CustomError, response::default_response},
    middleware::auth::AuthInfo,
};

pub async fn update_content_room<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Extension(mut token_manager): Extension<SharedTokenManager>,
    State(notification): State<Arc<NotificationUsecaseImpl<NotificationRepoImpl>>>,
    Path(room_id): Path<i32>,
    Json(update_room_req): Json<UpdateRoomRequest>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    if update_room_req.get_contents().is_empty() {
        return CustomError::ValidationError("Contents is empty".to_string()).into_response();
    }

    let mut token_manager_guard = token_manager.lock().await;
    let fcm_access_token = token_manager_guard.get_token().await.unwrap();

    match usecase
        .update_content_room(room_id, &update_room_req, &notification, &fcm_access_token)
        .await
    {
        Ok(_) => {
            tracing::info!("Updated: {}", &room_id);
            (StatusCode::OK, default_response()).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
