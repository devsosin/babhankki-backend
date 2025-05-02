use std::sync::Arc;

use axum::{Extension, extract::Path, response::IntoResponse};
use hyper::StatusCode;

use crate::{
    domain::content::usecase::ContentUsecase,
    global::{errors::CustomError, response::default_response},
    middleware::auth::AuthInfo,
};

pub async fn update_content<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(content_id): Path<i32>,
) -> impl IntoResponse
where
    T: ContentUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.update_content(content_id).await {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
