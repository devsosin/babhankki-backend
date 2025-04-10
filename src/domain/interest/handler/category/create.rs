use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::interest::{dto::category::request::NewCategory, usecase::InterestUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn create_category<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_category): Json<NewCategory>,
) -> impl IntoResponse
where
    T: InterestUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_category(&new_category).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 관심사 카테고리 생성 완료", "category_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
