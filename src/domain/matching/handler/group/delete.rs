use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::{
    domain::{
        matching::usecase::MatchingUsecase,
        notification::{repository::NotificationRepoImpl, usecase::NotificationUsecaseImpl},
    },
    global::response::default_response,
    middleware::auth::AuthInfo,
};

pub async fn delete_group<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
    State(notification): State<Arc<NotificationUsecaseImpl<NotificationRepoImpl>>>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase
        .delete_group(auth_info.get_user_id(), matching_id, &notification)
        .await
    {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
