use std::sync::Arc;

use axum::{Extension, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    domain::interest::{dto::response::InterestResponse, usecase::InterestUsecase},
    global::response::DataResponse,
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct UserInterestResponse {
    interests: Vec<InterestResponse>,
}

pub async fn read_user_interests<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: InterestUsecase,
{
    match usecase.read_user_interests(auth_info.get_user_id()).await {
        Ok(result) => {
            let data_response = DataResponse::new(UserInterestResponse { interests: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
