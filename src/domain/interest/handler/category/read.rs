use std::sync::Arc;

use axum::{Extension, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    domain::interest::{entity::Category, usecase::InterestUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CategoryResponse {
    categories: Vec<Category>,
}

pub async fn read_categories<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: InterestUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.read_categories().await {
        Ok(result) => {
            let data_response = DataResponse::new(CategoryResponse { categories: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
