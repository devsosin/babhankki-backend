use std::sync::Arc;

use axum::{Extension, extract::Path, http::StatusCode, response::IntoResponse};

use crate::{
    domain::restaurant::usecase::RestaurantUsecase,
    global::{errors::CustomError, response::default_response},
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
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
