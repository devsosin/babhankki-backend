use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::room::{
        dto::selso::request::{NewSelsoQuiz, NewSelsoVote},
        usecase::RoomUsecase,
    },
    middleware::auth::AuthInfo,
};

pub async fn create_selso_quiz<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(room_id): Path<i32>,
    Json(new_selso_quiz): Json<NewSelsoQuiz>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .create_selso_quiz(auth_info.get_user_id(), room_id, &new_selso_quiz)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 자기소개 퀴즈 생성 완료", "selso_quiz_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}

pub async fn create_selso_vote<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path((_, quiz_id)): Path<(i32, i64)>,
    Json(new_selso_vote): Json<NewSelsoVote>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .create_selso_vote(auth_info.get_user_id(), quiz_id, &new_selso_vote)
        .await
    {
        Ok(id) => (
            StatusCode::CREATED,
            Json(json!({"message": "신규 자기소개 퀴즈 투표 완료", "selso_vote_id": id})),
        )
            .into_response(),
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
