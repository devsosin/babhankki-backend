use std::sync::Arc;

use axum::{response::IntoResponse, Extension, Json};
use hyper::StatusCode;
use serde_json::json;

use crate::{
    domain::{
        auth::usecase::signup::SignupUserUsecase,
        user::{
            dto::request::NewUser,
            utils::validator::{validation_email, validation_password_strength, validation_phone},
        },
    },
    global::errors::CustomError,
};

pub(crate) async fn signup<T>(
    Extension(usecase): Extension<Arc<T>>,
    Json(new_user): Json<NewUser>,
) -> impl IntoResponse
where
    T: SignupUserUsecase,
{
    if !validation_email(new_user.get_email()) {
        return CustomError::ValidationError("Email validation".to_string()).into_response();
    }

    if !new_user.is_password_matching() {
        return CustomError::ValidationError("Password maching".to_string()).into_response();
    }

    if let Err(_) = validation_password_strength(new_user.password()) {
        return CustomError::ValidationError("Password validation".to_string()).into_response();
    }

    if let Some(phone) = new_user.get_phone() {
        if !validation_phone(phone) {
            return CustomError::ValidationError("Phone validation".to_string()).into_response();
        }
    }

    match usecase.signup_user(new_user).await {
        Ok(id) => (StatusCode::CREATED, Json(json!({"user_id": id}))).into_response(),
        Err(e) => e.as_ref().into_response(),
    }
}