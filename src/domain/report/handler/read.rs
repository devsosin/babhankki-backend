use std::sync::Arc;

use axum::{Extension, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    domain::report::{entity::Report, usecase::ReportUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct ReportResponse {
    reports: Vec<Report>,
}

pub async fn read_reports<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
) -> impl IntoResponse
where
    T: ReportUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    match usecase.read_reports().await {
        Ok(result) => {
            let data_response = DataResponse::new(ReportResponse { reports: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
