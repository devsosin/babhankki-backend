use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::room::{
        dto::selso::request::{NewSelsoQuiz, NewSelsoVote},
        usecase::RoomUsecase,
    },
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateSelsoResponse {
    selso_quiz_id: i64,
}

pub async fn create_selso_quiz<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(room_id): Path<i32>,
    Json(new_selso_quiz): Json<NewSelsoQuiz>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if let Err(e) = new_selso_quiz.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .create_selso_quiz(auth_info.get_user_id(), room_id, &new_selso_quiz)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateSelsoResponse { selso_quiz_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}

#[derive(Serialize)]
struct CreateVoteResponse {
    selso_vote_id: i64,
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
        Ok(id) => {
            let response = CreateVoteResponse { selso_vote_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
