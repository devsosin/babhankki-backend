use std::sync::Arc;

use axum::{Extension, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    domain::restaurant::{entity::Restaurant, usecase::RestaurantUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct RestaurantResponse {
    restaurants: Vec<Restaurant>,
}

pub async fn read_restaurants<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: RestaurantUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.read_restaurants().await {
        Ok(result) => {
            let data_response = DataResponse::new(RestaurantResponse {
                restaurants: result,
            });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
