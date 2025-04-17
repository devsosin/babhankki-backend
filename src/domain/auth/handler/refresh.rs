use std::sync::Arc;

use axum::{
    Extension,
    response::{IntoResponse, Response},
};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use hyper::{HeaderMap, StatusCode, header};
use serde_json::json;

use crate::{
    config::jwt::AuthConfig,
    domain::auth::{
        usecase::refresh::RefreshTokenUsecase,
        utils::jwt::{create_jwt, decode_jwt},
    },
    global::errors::CustomError,
};

pub async fn refresh_token<T>(
    Extension(usecase): Extension<Arc<T>>,
    Extension(auth_config): Extension<Arc<AuthConfig>>,
    headers: HeaderMap,
    cookie_jar: CookieJar,
) -> impl IntoResponse
where
    T: RefreshTokenUsecase,
{
    // header에서 가져오기 없으면
    let token = cookie_jar
        .get("refresh")
        .map(|cookie| cookie.value().to_string())
        .or_else(|| {
            headers
                .get("refresh")
                .and_then(|refresh_header| refresh_header.to_str().ok())
                .and_then(|refresh_value| Some(refresh_value.to_string()))
        });

    let token = if let Some(token) = token {
        token
    } else {
        return CustomError::Unauthorized("Refresh".to_string()).into_response();
    };

    let claims = match decode_jwt(&token, &auth_config.get_refresh()) {
        Ok(r) => r,
        Err(_) => return CustomError::Unauthorized("Refresh".to_string()).into_response(),
    };

    let id = claims.sub;

    let user_info = match usecase.refresh(id).await {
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

    let mut response = Response::new(json!({"message": "성공"}).to_string());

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
