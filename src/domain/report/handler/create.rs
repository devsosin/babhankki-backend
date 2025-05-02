use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;
use validator::Validate;

use crate::{
    domain::report::{dto::request::NewReport, usecase::ReportUsecase},
    global::{errors::CustomError, response::DataResponse},
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateReportResponse {
    report_id: i64,
}

pub async fn create_report<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_report): Json<NewReport>,
) -> impl IntoResponse
where
    T: ReportUsecase,
{
    if let Err(e) = new_report.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase
        .create_report(auth_info.get_user_id(), &new_report)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateReportResponse { report_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
