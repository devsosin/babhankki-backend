use std::sync::Arc;

use axum::{Extension, extract::Path, http::StatusCode, response::IntoResponse};

use crate::{
    domain::room::usecase::RoomUsecase, global::response::default_response,
    middleware::auth::AuthInfo,
};

pub async fn update_selso_quiz<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Path(quiz_id): Path<i64>,
) -> impl IntoResponse
where
    T: RoomUsecase,
{
    match usecase
        .update_selso_quiz(auth_info.get_user_id(), quiz_id)
        .await
    {
        Ok(_) => {
            tracing::info!("Updated: {}", &quiz_id);
            (StatusCode::OK, default_response()).into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
