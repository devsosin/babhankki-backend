use std::sync::Arc;

use axum::{Extension, Json, extract::Query, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{
    domain::notification::{dto::request::SearchParam, usecase::NotificationUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

pub async fn read_notifications<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<SearchParam>,
) -> impl IntoResponse
where
    T: NotificationUsecase,
{
    let search_param = params.0;
    if !search_param.is_valid() {
        return CustomError::ValidationError("size".to_string()).into_response();
    }

    match usecase
        .read_notifications(
            auth_info.get_user_id(),
            search_param.get_page(),
            search_param.get_size(),
        )
        .await
    {
        Ok(result) => (StatusCode::OK, Json(json!({"data": result}))).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
