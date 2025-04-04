use std::sync::Arc;

use axum::{Extension, Json, extract::Path, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::matching::{dto::group::request::NewMatchingGroup, usecase::MatchingUsecase},
    global::errors::CustomError,
    middleware::auth::AuthInfo,
};

const MAX_MEMBER: usize = 6;

pub async fn create_groups<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
    Json(new_groups): Json<Vec<NewMatchingGroup>>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    if !auth_info.is_admin() {
        return CustomError::Unauthorized("Not Admin".to_string()).into_response();
    }

    // 최대 6명
    if new_groups.len() > MAX_MEMBER {
        return CustomError::ValidationError("Too many members".to_string()).into_response();
    }

    match usecase.create_groups(matching_id, &new_groups).await {
        Ok(ids) => {
            tracing::info!(
                "Created: {}",
                ids.iter()
                    .map(|id| id.to_string())
                    .collect::<Vec<String>>()
                    .join(", ")
            );
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 그룹 생성 완료", "group_ids": ids})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
