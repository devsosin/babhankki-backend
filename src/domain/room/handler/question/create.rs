use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::room::{dto::question::request::NewQuestionVote, usecase::RoomUsecase},
    middleware::auth::AuthInfo,
};

pub async fn create_question_vote<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(room_id): Path<i32>,
    Json(new_question_vote): Json<NewQuestionVote>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .create_question_vote(auth_info.get_user_id(), room_id, &new_question_vote)
        .await
    {
        Ok(id) => (
            StatusCode::CREATED,
            Json(json!({"message": "신규 질문 투표 완료", "question_vote_id": id})),
        )
            .into_response(),
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
