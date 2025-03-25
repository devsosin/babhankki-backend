// Rust Base Library
use std::sync::Arc;

// Axum
use axum::{Router, http::StatusCode};

use config::{aws::get_bucket, jwt::get_config};
// Env
use dotenv::dotenv;

// Logging
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// User Defined Modules
pub mod config {
    pub mod aws;
    pub mod database;
    pub mod jwt;
}

pub mod middleware {}

pub mod domain {
    pub mod auth;
    pub mod banner;
    pub mod content;
    pub mod image;
    pub mod lucky;
    pub mod restaurant;
    pub mod user;
}

pub mod global {
    pub mod api;
    pub mod constants;
    pub mod errors;
    pub mod utils;
}

use crate::domain::{
    auth::route::get_router as auth_router, image::route::get_router as image_router,
    restaurant::route::get_router as restaurant_router,
};

#[tokio::main]
async fn main() {
    // 환경변수 로드
    dotenv().ok();

    // 로깅 설정
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let pool = config::database::create_connection_pool().await;
    let pool = Arc::new(pool);

    let auth_config = Arc::new(get_config());

    let bucket = Arc::new(get_bucket());

    // public router
    let auth_router = auth_router(&pool, &auth_config);
    let image_router = image_router(&pool, &bucket);
    let restaurant_router = restaurant_router(&pool);
    let public_router = Router::new()
        .nest("/api/v1/auth", auth_router)
        .nest("/api/v1/image", image_router)
        .nest("/api/v1/restaurant", restaurant_router);

    // private router

    let app = Router::new()
        .route(
            "/api/v1",
            axum::routing::get(|| async { "{\"status\": \"OK\"}" }),
        )
        .merge(public_router);

    let app =
        app.fallback(|| async { (StatusCode::NOT_FOUND, "존재하지 않는 API입니다.") });

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}
