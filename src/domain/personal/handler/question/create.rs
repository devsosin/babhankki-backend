use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::personal::{dto::question::request::NewPersonalQuestion, usecase::PersonalUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn create_question<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_question): Json<NewPersonalQuestion>,
) -> impl IntoResponse
where
    T: PersonalUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_question(&new_question).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 성향 질문 생성 완료", "personal_question_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
