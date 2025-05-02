use std::sync::Arc;

use axum::{Extension, http::StatusCode, response::IntoResponse};

use crate::{
    domain::personal::usecase::PersonalUsecase, global::response::DataResponse,
    middleware::auth::AuthInfo,
};

pub async fn read_test<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: PersonalUsecase,
{
    match usecase.read_test(auth_info.get_user_id()).await {
        Ok(result) => (StatusCode::OK, DataResponse::new(result)).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
