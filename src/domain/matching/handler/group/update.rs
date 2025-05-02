use std::sync::Arc;

use axum::{Extension, extract::Path, http::StatusCode, response::IntoResponse};

use crate::{
    domain::matching::usecase::MatchingUsecase, global::response::default_response,
    middleware::auth::AuthInfo,
};

pub async fn update_group<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(matching_id): Path<i32>,
) -> impl IntoResponse
where
    T: MatchingUsecase,
{
    match usecase
        .update_group(auth_info.get_user_id(), matching_id)
        .await
    {
        Ok(_) => (StatusCode::OK, default_response()).into_response(),
        Err(err) => err.as_ref().into_response(),
    }
}
