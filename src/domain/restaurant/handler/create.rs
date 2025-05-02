use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::restaurant::{dto::request::NewRestaurant, usecase::RestaurantUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateRestaurantResponse {
    restaurant_id: i32,
}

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

    if let Err(e) = new_restaurant.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase.create_restaurant(&new_restaurant).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateRestaurantResponse { restaurant_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
