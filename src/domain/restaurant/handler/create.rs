use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::restaurant::{dto::request::NewRestaurant, usecase::RestaurantUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn create_restaurant<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_restaurant): Json<NewRestaurant>,
) -> impl IntoResponse
where
    T: RestaurantUsecase,
{
    tracing::debug!("CALL: Create Restaurant");
    tracing::info!("Create Restaurant : {}", new_restaurant.get_name());

    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.create_restaurant(&new_restaurant).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 식당 생성 완료", "restaurant_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
