use std::sync::Arc;

use chrono::{NaiveDate, NaiveTime, Utc};

use crate::global::errors::CustomError;

use super::{
    dto::{category::request::NewCategory, request::NewInterest, response::InterestResponse},
    entity::Category,
    repository::InterestRepository,
};

pub struct InterestUsecaseImpl<T>
where
    T: InterestRepository,
{
    repository: T,
}

impl<T> InterestUsecaseImpl<T>
where
    T: InterestRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait InterestUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_category(&self, new_category: &NewCategory) -> Result<i32, Arc<CustomError>>;
    async fn read_categories(&self) -> Result<Vec<Category>, Arc<CustomError>>;
    async fn delete_category(&self, category_id: i32) -> Result<(), Arc<CustomError>>;

    async fn create_interest(
        &self,
        category_id: i32,
        new_interest: &NewInterest,
    ) -> Result<i32, Arc<CustomError>>;
    async fn read_interests(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<InterestResponse>, Arc<CustomError>>;
    async fn delete_interest(&self, interest_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_interest(&self, interest_id: i32) -> Result<(), Arc<CustomError>>;

    async fn create_user_interests(
        &self,
        user_id: i64,
        interest_ids: &Vec<i32>,
    ) -> Result<Vec<i64>, Arc<CustomError>>;
    async fn read_user_interests(
        &self,
        user_id: i64,
    ) -> Result<Vec<InterestResponse>, Arc<CustomError>>;
}

impl<T> InterestUsecase for InterestUsecaseImpl<T>
where
    T: InterestRepository,
{
    async fn create_category(&self, new_category: &NewCategory) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_category(new_category.to_entity())
            .await
    }

    async fn read_categories(&self) -> Result<Vec<Category>, Arc<CustomError>> {
        self.repository.get_categories().await
    }

    async fn delete_category(&self, category_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_category(category_id).await
    }

    async fn create_interest(
        &self,
        category_id: i32,
        new_interest: &NewInterest,
    ) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_interest(new_interest.to_entity(category_id))
            .await
    }

    async fn read_interests(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<InterestResponse>, Arc<CustomError>> {
        let result = self
            .repository
            .get_interests(is_active)
            .await?
            .iter()
            .map(|ir| ir.to_response())
            .collect::<Vec<InterestResponse>>();

        Ok(result)
    }

    async fn delete_interest(&self, interest_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_interest(interest_id).await
    }

    async fn update_interest(&self, interest_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_interest(interest_id).await
    }

    async fn create_user_interests(
        &self,
        user_id: i64,
        interest_ids: &Vec<i32>,
    ) -> Result<Vec<i64>, Arc<CustomError>> {
        self.repository
            .save_user_interests(user_id, interest_ids)
            .await
    }

    async fn read_user_interests(
        &self,
        user_id: i64,
    ) -> Result<Vec<InterestResponse>, Arc<CustomError>> {
        let result = self
            .repository
            .get_user_interests(user_id)
            .await?
            .iter()
            .map(|ir| ir.to_response())
            .collect::<Vec<InterestResponse>>();

        Ok(result)
    }
}
