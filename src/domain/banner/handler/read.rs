use std::sync::Arc;

use axum::{Extension, Json, extract::Query, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::banner::{dto::request::SearchParam, usecase::BannerUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn read_banners<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<SearchParam>,
) -> impl IntoResponse
where
    T: BannerUsecase,
{
    if params.get_is_active().is_none() && !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.read_banners(&params.get_is_active()).await {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
