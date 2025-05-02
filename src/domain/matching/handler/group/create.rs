use std::sync::Arc;

use axum::{Extension, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde::Serialize;

use crate::{
    domain::matching::usecase::MatchingUsecase, global::response::DataResponse,
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct CreateGroupResponse {
    group_id: i64,
}

pub async fn create_group<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase
        .create_group(auth_info.get_user_id(), matching_id)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            let response = CreateGroupResponse { group_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
