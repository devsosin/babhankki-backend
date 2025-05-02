use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{get, post},
};

use sqlx::PgPool;

use crate::AppState;

use super::{
    handler::{create::create_report, read::read_reports},
    repository::ReportRepoImpl,
    usecase::ReportUsecaseImpl,
};

pub fn get_router(pool: &Arc<PgPool>) -> Router<AppState> {
    let repository = ReportRepoImpl::new(pool.clone());
    let usecase = ReportUsecaseImpl::new(repository);

    Router::new()
        .route(
            "/",
            post(create_report::<ReportUsecaseImpl<ReportRepoImpl>>),
        )
        .route("/", get(read_reports::<ReportUsecaseImpl<ReportRepoImpl>>))
        .layer(Extension(Arc::new(usecase)))
}
