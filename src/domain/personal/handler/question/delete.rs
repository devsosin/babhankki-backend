use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::personal::usecase::PersonalUsecase, global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn delete_question<T>(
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

    match usecase.delete_question(question_id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "성공"}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
