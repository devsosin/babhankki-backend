use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::interest::{dto::category::request::NewCategory, usecase::InterestUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateCategoryResponse {
    category_id: i32,
}

pub async fn create_category<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_category): Json<NewCategory>,
) -> impl IntoResponse
where
    T: InterestUsecase,
{
    if let Err(e) = new_category.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_category(&new_category).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateCategoryResponse { category_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
