use std::sync::Arc;

use axum::{
    Json, body::Body, extract::State, http::Request, middleware::Next, response::IntoResponse,
};
use axum_extra::extract::CookieJar;
use hyper::{StatusCode, header};
use serde::Serialize;

use crate::{config::jwt::AuthConfig, domain::auth::utils::jwt::decode_jwt};

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct AuthInfo {
    pub user_id: i64,
    pub is_admin: bool,
}

impl AuthInfo {
    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn is_admin(&self) -> bool {
        self.is_admin
    }
}

pub async fn verify(
    cookie_jar: CookieJar,
    State(config): State<Arc<AuthConfig>>,
    mut req: Request<Body>,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let token = cookie_jar
        .get("Authorization")
        .map(|cookie| cookie.value().to_string())
        .or_else(|| {
            req.headers()
                .get(header::AUTHORIZATION)
                .and_then(|auth_header| auth_header.to_str().ok())
                .and_then(|auth_value| {
                    if auth_value.starts_with("Bearer") {
                        Some(auth_value[7..].to_owned())
                    } else {
                        None
                    }
                })
        });

    let token = token.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                message: "토큰 검증 실패".to_string(),
            }),
        )
    })?;
    let token = token.replace("Bearer ", "");

    let claims = decode_jwt(&token, &config.get_access()).map_err(|e| {
        let err_msg = format!("Error(Verify): {:?}", &e);
        tracing::error!("{}", err_msg);

        (
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                message: "토큰 검증 실패".to_string(),
            }),
        )
    })?;

    let user_id = claims.sub;
    let is_admin = claims.is_admin;

    let auth_info = AuthInfo { user_id, is_admin };

    req.extensions_mut().insert(auth_info);
    Ok(next.run(req).await)
}
