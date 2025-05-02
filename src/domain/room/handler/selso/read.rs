use std::sync::Arc;

use axum::{Extension, extract::Path, http::StatusCode, response::IntoResponse};

use crate::{
    domain::room::usecase::RoomUsecase, global::response::DataResponse, middleware::auth::AuthInfo,
};

pub async fn read_selso_quiz<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path((room_id, user_id)): Path<(i32, i64)>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .read_selso_quiz(auth_info.get_user_id(), room_id, user_id)
        .await
    {
        Ok(result) => (StatusCode::OK, DataResponse::new(result)).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn read_selso_vote<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path((_, quiz_id)): Path<(i32, i64)>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .read_selso_vote(auth_info.get_user_id(), quiz_id)
        .await
    {
        Ok(result) => (StatusCode::OK, DataResponse::new(result)).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
