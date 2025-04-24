// 신고 생성 시 matching의 group에 속해있고 참석일시 있어야 가능

use sqlx::PgPool;
use std::sync::Arc;

use crate::global::errors::CustomError;

use super::entity::Report;

use get_list::get_reports;
use save::save_report;

mod get_list;
mod save;

pub struct ReportRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait ReportRepository: Send + Sync {
    async fn save_report(&self, report: Report) -> Result<i64, Arc<CustomError>>;
    async fn get_reports(&self) -> Result<Vec<Report>, Arc<CustomError>>;
}

impl ReportRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl ReportRepository for ReportRepoImpl {
    async fn save_report(&self, report: Report) -> Result<i64, Arc<CustomError>> {
        save_report(&self.pool, report).await
    }

    async fn get_reports(&self) -> Result<Vec<Report>, Arc<CustomError>> {
        get_reports(&self.pool).await
    }
}
