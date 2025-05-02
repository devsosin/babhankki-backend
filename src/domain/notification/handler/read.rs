use std::sync::Arc;

use axum::{Extension, extract::Query, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::notification::{
        dto::request::SearchParam, entity::Notification, usecase::NotificationUsecase,
    },
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct NotificationtResponse {
    notifications: Vec<Notification>,
}

pub async fn read_notifications<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    params: Query<SearchParam>,
) -> impl IntoResponse
where
    T: NotificationUsecase,
{
    let search_param = params.0;
    if let Err(e) = search_param.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .read_notifications(
            auth_info.get_user_id(),
            search_param.get_page(),
            search_param.get_size(),
        )
        .await
    {
        Ok(result) => {
            let data_response = DataResponse::new(NotificationtResponse {
                notifications: result,
            });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
