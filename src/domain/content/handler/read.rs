use std::sync::Arc;

use axum::{Extension, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    domain::content::{entity::Content, usecase::ContentUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct ContentResponse {
    contents: Vec<Content>,
}

pub async fn read_contents<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: ContentUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.read_contents().await {
        Ok(result) => {
            let data_response = DataResponse::new(ContentResponse { contents: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
