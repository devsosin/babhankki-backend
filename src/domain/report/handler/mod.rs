use std::sync::Arc;

use axum::{
    Extension, Router,
    routing::{get, post},
};
use sqlx::PgPool;

use create::create_report;
use read::read_reports;

mod create;
mod read;

use super::{repository::ReportRepoImpl, usecase::ReportUsecaseImpl};

pub fn get_router(pool: &Arc<PgPool>) -> Router {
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
