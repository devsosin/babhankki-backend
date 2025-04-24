use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::report::{dto::request::NewReport, usecase::ReportUsecase},
    middleware::auth::AuthInfo,
};

pub async fn create_report<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_report): Json<NewReport>,
) -> impl IntoResponse
where
    T: ReportUsecase,
{
    match usecase
        .create_report(auth_info.get_user_id(), &new_report)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 신고 생성 완료", "report_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
