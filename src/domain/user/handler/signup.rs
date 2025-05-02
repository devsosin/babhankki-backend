use std::sync::Arc;

use axum::{Extension, Json, response::IntoResponse};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::{auth::usecase::signup::SignupUserUsecase, user::dto::request::NewUser},
    global::errors::CustomError,
};

#[derive(Serialize)]
struct CreateUserResponse {
    user_id: i64,
}

pub(crate) async fn signup<T>(
    Extension(usecase): Extension<Arc<T>>,
    Json(new_user): Json<NewUser>,
) -> impl IntoResponse
where
    T: SignupUserUsecase,
{
    if let Err(e) = new_user.validate() {
        return CustomError::ValidationError(e.to_string()).into_response();
    }

    match usecase.signup_user(new_user).await {
        Ok(id) => {
            let response = CreateUserResponse { user_id: id };
            let data_response = DataResponse::new(response);

            (StatusCode::CREATED, data_response).into_response()
        }
        Err(e) => e.as_ref().into_response(),
    }
}
