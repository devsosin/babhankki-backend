use std::sync::Arc;

use axum::{Extension, extract::Path, response::IntoResponse};
use hyper::StatusCode;

use crate::{
    domain::interest::usecase::InterestUsecase,
    global::{errors::CustomError, response::default_response},
    middleware::auth::AuthInfo,
};

pub async fn update_interest<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(interest_id): Path<i32>,
) -> impl IntoResponse
where
    T: InterestUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.update_interest(interest_id).await {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
