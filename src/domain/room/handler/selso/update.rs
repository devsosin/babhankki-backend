use std::sync::Arc;

use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::{domain::room::usecase::RoomUsecase, middleware::auth::AuthInfo};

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
            (
                StatusCode::OK,
                Json(json!({"message": "자기소개 공개 완료"})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}

// multi create room_contents
