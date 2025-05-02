use std::sync::Arc;

use axum::{Extension, extract::Path, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::{
    domain::matching::{dto::group::response::GroupMemberResponse, usecase::MatchingUsecase},
    global::response::DataResponse,
    middleware::auth::AuthInfo,
};

#[derive(Serialize)]
struct GroupResponse {
    members: Vec<GroupMemberResponse>,
}

pub async fn read_group_members<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase
        .get_group_members(auth_info.get_user_id(), matching_id)
        .await
    {
        Ok(result) => {
            let data_response = DataResponse::new(GroupResponse { members: result });
            (StatusCode::OK, data_response).into_response()
        }
        Err(err) => err.as_ref().into_response(),
    }
}
