use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::domain::content::{dto::request::NewContent, usecase::ContentUsecase};

pub async fn create_content<T>(
    Extension(usecase): Extension<Arc<T>>,
    // Extension(user_id): Extension<i64>,
    Json(new_content): Json<NewContent>,
) -> impl IntoResponse
where
    T: ContentUsecase,
{
    tracing::debug!("CALL: Create Content");
    tracing::info!("Create Content : {}", new_content.get_question());

    match usecase.create_content(&new_content).await {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 컨텐츠 생성 완료", "content_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
