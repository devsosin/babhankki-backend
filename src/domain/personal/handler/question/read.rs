use std::sync::Arc;

use axum::{Extension, extract::Query, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    domain::personal::{
        dto::question::request::SearchParam, entity::PersonalQuestion, usecase::PersonalUsecase,
    },
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct PersonalQuestionResponse {
    questions: Vec<PersonalQuestion>,
}

pub async fn read_questions<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<SearchParam>,
) -> impl IntoResponse
where
    T: PersonalUsecase,
{
    if params.get_is_active().is_none() && !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.read_questions(&params.get_is_active()).await {
        Ok(result) => {
            let data_response = DataResponse::new(PersonalQuestionResponse { questions: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
