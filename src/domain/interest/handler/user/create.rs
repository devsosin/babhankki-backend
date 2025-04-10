use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::interest::{dto::user::request::NewUserInterests, usecase::InterestUsecase},
    middleware::auth::AuthInfo,
};

pub async fn create_user_interests<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_info): Extension<AuthInfo>,
    Json(new_user_interests): Json<NewUserInterests>,
) -> impl IntoResponse
where
    T: InterestUsecase,
{
    match usecase
        .create_user_interests(
            auth_info.get_user_id(),
            new_user_interests.get_interest_ids(),
        )
        .await
    {
        Ok(ids) => {
            let target_ids = ids
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<String>>()
                .join(", ");
            tracing::info!("Created: {}", target_ids);
            (
                StatusCode::CREATED,
                Json(json!({"message": "신규 유저 관심사 생성 완료", "user_interest_ids": target_ids})),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!("Error: {:?}", err);
            err.into_response()
        }
    }
}
