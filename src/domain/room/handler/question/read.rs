use std::sync::Arc;

use axum::{Extension, extract::Path, response::IntoResponse};
use hyper::StatusCode;

use crate::{
    domain::room::usecase::RoomUsecase, global::response::DataResponse, middleware::auth::AuthInfo,
};

pub async fn read_questions<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(room_id): Path<i32>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .read_questions(auth_info.get_user_id(), room_id)
        .await
    {
        Ok(result) => (StatusCode::OK, DataResponse::new(result)).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}

pub async fn read_question_votes<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(room_id): Path<i32>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .read_question_votes(auth_info.get_user_id(), room_id)
        .await
    {
        Ok(result) => (StatusCode::OK, DataResponse::new(result)).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
