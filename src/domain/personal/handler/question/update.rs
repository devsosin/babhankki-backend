use std::sync::Arc;

use axum::{Extension, extract::Path, http::StatusCode, response::IntoResponse};

use crate::{
    domain::personal::usecase::PersonalUsecase,
    global::{errors::CustomError, response::default_response},
    middleware::auth::AuthInfo,
};

pub async fn update_question<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(question_id): Path<i32>,
) -> impl IntoResponse
where
    T: PersonalUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.update_question(question_id).await {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
