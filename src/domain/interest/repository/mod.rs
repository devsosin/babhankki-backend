use entity::InterestResult;
use sqlx::PgPool;
use std::sync::Arc;
use update::update_interest;
use user::{get_list::get_user_interests, save::save_user_interest};

use crate::global::errors::CustomError;

use super::entity::{Category, Interest};

use category::{delete::delete_category, get_list::get_categories, save::save_category};
use delete::delete_interest;
use get_list::get_interests;
use save::save_interest;

mod category {
    pub mod delete;
    pub mod get_list;
    pub mod save;
}

mod user {
    pub mod get_list;
    pub mod save;
}

mod delete;
mod get_list;
mod save;
mod update;

mod entity;

pub struct InterestRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait InterestRepository: Send + Sync {
    async fn save_category(&self, category: Category) -> Result<i32, Arc<CustomError>>;
    async fn get_categories(&self) -> Result<Vec<Category>, Arc<CustomError>>;
    async fn delete_category(&self, category_id: i32) -> Result<(), Arc<CustomError>>;

    async fn save_interest(&self, interest: Interest) -> Result<i32, Arc<CustomError>>;
    async fn get_interests(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<InterestResult>, Arc<CustomError>>;
    async fn delete_interest(&self, interest_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_interest(&self, interest_id: i32) -> Result<(), Arc<CustomError>>;

    async fn save_user_interests(
        &self,
        user_id: i64,
        interest_ids: &Vec<i32>,
    ) -> Result<Vec<i64>, Arc<CustomError>>;
    async fn get_user_interests(
        &self,
        user_id: i64,
    ) -> Result<Vec<InterestResult>, Arc<CustomError>>;
}

impl InterestRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl InterestRepository for InterestRepoImpl {
    async fn save_category(&self, category: Category) -> Result<i32, Arc<CustomError>> {
        save_category(&self.pool, category).await
    }

    async fn get_categories(&self) -> Result<Vec<Category>, Arc<CustomError>> {
        get_categories(&self.pool).await
    }

    async fn delete_category(&self, category_id: i32) -> Result<(), Arc<CustomError>> {
        delete_category(&self.pool, category_id).await
    }

    async fn save_interest(&self, interest: Interest) -> Result<i32, Arc<CustomError>> {
        save_interest(&self.pool, interest).await
    }

    async fn get_interests(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<InterestResult>, Arc<CustomError>> {
        get_interests(&self.pool, is_active).await
    }

    async fn delete_interest(&self, interest_id: i32) -> Result<(), Arc<CustomError>> {
        delete_interest(&self.pool, interest_id).await
    }

    async fn update_interest(&self, interest_id: i32) -> Result<(), Arc<CustomError>> {
        update_interest(&self.pool, interest_id).await
    }

    async fn save_user_interests(
        &self,
        user_id: i64,
        interest_ids: &Vec<i32>,
    ) -> Result<Vec<i64>, Arc<CustomError>> {
        save_user_interest(&self.pool, user_id, interest_ids).await
    }

    async fn get_user_interests(
        &self,
        user_id: i64,
    ) -> Result<Vec<InterestResult>, Arc<CustomError>> {
        get_user_interests(&self.pool, user_id).await
    }
}
