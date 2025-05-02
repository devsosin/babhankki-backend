use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::room::{dto::question::request::NewQuestionVote, usecase::RoomUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateVoteResponse {
    question_vote_id: i64,
}

pub async fn create_question_vote<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(room_id): Path<i32>,
    Json(new_question_vote): Json<NewQuestionVote>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    if let Err(e) = new_question_vote.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .create_question_vote(auth_info.get_user_id(), room_id, &new_question_vote)
        .await
    {
        Ok(id) => {
            let response = CreateVoteResponse {
                question_vote_id: id,
            };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
