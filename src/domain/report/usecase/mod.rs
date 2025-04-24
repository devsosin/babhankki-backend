use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{dto::request::NewReport, entity::Report, repository::ReportRepository};

pub struct ReportUsecaseImpl<T>
where
    T: ReportRepository,
{
    repository: T,
}

impl<T> ReportUsecaseImpl<T>
where
    T: ReportRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait ReportUsecase: Send + Sync {
    async fn create_report(
        &self,
        user_id: i64,
        new_report: &NewReport,
    ) -> Result<i64, Arc<CustomError>>;
    async fn read_reports(&self) -> Result<Vec<Report>, Arc<CustomError>>;
}

impl<T> ReportUsecase for ReportUsecaseImpl<T>
where
    T: ReportRepository,
{
    async fn create_report(
        &self,
        user_id: i64,
        new_report: &NewReport,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_report(new_report.to_entity(user_id))
            .await
    }

    async fn read_reports(&self) -> Result<Vec<Report>, Arc<CustomError>> {
        self.repository.get_reports().await
    }
}
