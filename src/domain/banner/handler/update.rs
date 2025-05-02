use std::sync::Arc;

use axum::{Extension, extract::Path, response::IntoResponse};
use hyper::StatusCode;

use crate::{
    domain::banner::usecase::BannerUsecase,
    global::{errors::CustomError, response::default_response},
    middleware::auth::AuthInfo,
};

// 사용여부 변경
pub async fn update_banner<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(banner_id): Path<i32>,
) -> impl IntoResponse
where
    T: BannerUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.update_banner(banner_id).await {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
