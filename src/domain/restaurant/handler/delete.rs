use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::restaurant::usecase::RestaurantUsecase, global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn delete_restaurant<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(restaurant_id): Path<i32>,
) -> impl IntoResponse
where
    T: RestaurantUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.delete_restaurant(restaurant_id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "성공"}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
