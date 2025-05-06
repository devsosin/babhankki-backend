// Rust Base Library
use std::sync::Arc;
use tokio::sync::Mutex;

// Axum
use axum::{Extension, Router, extract::FromRef, http::StatusCode};
use hyper::{
    Method,
    header::{AUTHORIZATION, CONTENT_TYPE},
};
use tower_http::cors::{AllowOrigin, CorsLayer};

// Env
use dotenv::dotenv;

// Logging
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// User Defined Modules
pub mod config {
    pub mod aws;
    pub mod database;
    pub mod google;
    pub mod jwt;
}

pub mod middleware;

pub mod domain {
    pub mod auth;
    pub mod banner;
    pub mod content;
    pub mod image;
    pub mod interest;
    pub mod matching;
    pub mod notification;
    pub mod personal;
    pub mod profile;
    pub mod push;
    pub mod report;
    pub mod restaurant;
    pub mod review;
    pub mod room;
    pub mod user;
}

pub mod global {
    pub mod api;
    pub mod constants;
    pub mod errors;
    pub mod response;
    pub mod utils;
}

use config::{aws::get_bucket, jwt::get_config};

use global::api::token::TokenManager;

use middleware::auth::verify;

use crate::domain::{
    auth::route::get_router as auth_router, banner::route::get_router as banner_router,
    content::route::get_router as content_router, image::route::get_router as image_router,
    interest::route::get_router as interest_router, matching::route::get_router as matching_router,
    notification::route::get_router as notification_router,
    personal::route::get_router as personal_router, profile::route::get_router as profile_router,
    push::route::get_router as push_router, report::route::get_router as report_router,
    restaurant::route::get_router as restaurant_router, review::route::get_router as review_router,
    room::route::get_router as room_router,
};
use domain::notification::{repository::NotificationRepoImpl, usecase::NotificationUsecaseImpl};

pub type SharedTokenManager = Arc<Mutex<TokenManager>>;

#[derive(Clone)]
pub struct AppState {
    notification: Arc<NotificationUsecaseImpl<NotificationRepoImpl>>,
}

impl FromRef<AppState> for Arc<NotificationUsecaseImpl<NotificationRepoImpl>> {
    fn from_ref(app_state: &AppState) -> Self {
        app_state.notification.clone()
    }
}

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

    let shared_token_manager = {
        let manager = TokenManager::new(&config::google::get_google_credential_location().await)
            .expect("Failed to create token manager");
        SharedTokenManager::new(Mutex::new(manager))
    };

    let pool = config::database::create_connection_pool().await;
    let pool = Arc::new(pool);

    let auth_config = Arc::new(get_config());

    let bucket = Arc::new(get_bucket());

    let notification_service =
        NotificationUsecaseImpl::new(NotificationRepoImpl::new(pool.clone()));

    // routers
    let auth_router = auth_router(&pool, &auth_config);
    let image_router = image_router(&pool, &bucket);
    let restaurant_router = restaurant_router(&pool);
    let banner_router = banner_router(&pool);
    let content_router = content_router(&pool);
    let notification_router = notification_router(&pool);
    let profile_router = profile_router(&pool);
    let personal_router = personal_router(&pool);
    let matching_router = matching_router(&pool);
    let review_router = review_router(&pool);
    let room_router = room_router(&pool);
    let interest_router = interest_router(&pool);
    let report_router = report_router(&pool);
    let push_router = push_router(&pool);

    // public router
    let public_router: Router<AppState> = Router::new().nest("/auth", auth_router);

    // private router
    let private_router: Router<AppState> = Router::new()
        .nest("/image", image_router)
        .nest("/restaurant", restaurant_router)
        .nest("/banner", banner_router)
        .nest("/content", content_router)
        .nest("/notification", notification_router)
        .nest("/profile", profile_router)
        .nest("/matching", matching_router)
        .nest("/review", review_router)
        .nest("/personal", personal_router)
        .nest("/room", room_router)
        .nest("/interest", interest_router)
        .nest("/report", report_router)
        .nest("/push", push_router)
        .layer(axum::middleware::from_fn_with_state(auth_config, verify))
        .layer(Extension(shared_token_manager));

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact("http://localhost".parse().unwrap())) // Replace with your frontend origin
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([CONTENT_TYPE, AUTHORIZATION])
        .allow_credentials(true); // Allow cookies and credentials

    let app_state = AppState {
        notification: Arc::new(notification_service),
    };

    let app = Router::new()
        .route(
            "/api/v1",
            axum::routing::get(|| async { "{\"status\": \"OK\"}" }),
        )
        .nest("/api/v1", public_router)
        .nest("/api/v1", private_router)
        .with_state(app_state)
        .layer(cors);

    let app =
        app.fallback(|| async { (StatusCode::NOT_FOUND, "존재하지 않는 API입니다.") });

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}
