use std::sync::Arc;

use axum::{
    Extension, Json,
    http::{Response, header},
    response::IntoResponse,
};
use axum_extra::extract::cookie::{Cookie, SameSite};

use hyper::StatusCode;
use serde_json::json;

use crate::{
    config::jwt::AuthConfig,
    domain::auth::{dto::req::LoginInfo, usecase::login::LoginUserUsecase, utils::jwt::create_jwt},
};

pub async fn login<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_config): Extension<Arc<AuthConfig>>,
    Json(login_info): Json<LoginInfo>,
) -> impl IntoResponse
where
    T: LoginUserUsecase,
{
    // 입력값 검증
    let user_info = match usecase.login(login_info).await {
        Ok(info) => info,
        Err(e) => return e.as_ref().into_response(),
    };

    // 토큰 생성
    let access_token = create_jwt(
        user_info.get_id(),
        Some(user_info.get_username().to_string()),
        user_info.is_admin(),
        auth_config.get_access(),
        60, // 1시간
    )
    .unwrap();
    let refresh_token = create_jwt(
        user_info.get_id(),
        Some(user_info.get_username().to_string()),
        false, // 보안용
        auth_config.get_refresh(),
        43200, // 30일
    )
    .unwrap();

    // 쿠키 추가
    let access_cookie = Cookie::build(("Authorization", format!("Bearer {}", access_token)))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Strict);
    let refresh_cookie = Cookie::build(("refresh", refresh_token))
        .path("/")
        .http_only(true);

    let mut response = Response::new(
        json!({"message": "성공", "has_profile": user_info.has_profile()}).to_string(),
    );

    let headers = response.headers_mut();
    headers.append(
        header::SET_COOKIE,
        access_cookie.to_string().parse().unwrap(),
    );
    headers.append(
        header::SET_COOKIE,
        refresh_cookie.to_string().parse().unwrap(),
    );

    (StatusCode::OK, response).into_response()
}
