// 사용여부 변경

use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::restaurant::{dto::request::EditRestaurant, usecase::RestaurantUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn update_restaurant<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(restaurant_id): Path<i32>,
    Json(edit_restaurant): Json<EditRestaurant>,
) -> impl IntoResponse
where
    T: RestaurantUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase
        .update_restaurant(restaurant_id, edit_restaurant)
        .await
    {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "성공"}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
