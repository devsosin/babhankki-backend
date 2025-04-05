use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::personal::{dto::request::NewPersonalTest, usecase::PersonalUsecase},
    middleware::auth::AuthInfo,
};

pub async fn create_test<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_test): Json<NewPersonalTest>,
) -> impl IntoResponse
where
    T: PersonalUsecase,
{
    match usecase
        .create_test(auth_info.get_user_id(), &new_test)
        .await
    {
        Ok(id) => {
            tracing::info!("Created: {}", id);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 성향 생성 완료", "test_id": id})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
