use std::sync::Arc;

use login::login;
use refresh::refresh;

use crate::{
    domain::user::{dto::response::UserInfo, repository::UserRepository},
    global::errors::CustomError,
};

use super::dto::request::LoginInfo;

mod login;
mod refresh;

pub struct AuthUsecaseImpl<T>
where
    T: UserRepository,
{
    repository: T,
}

impl<T> AuthUsecaseImpl<T>
where
    T: UserRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait AuthUsecase: Send + Sync {
    // reqDto, resDto
    async fn login(&self, login_info: &LoginInfo) -> Result<UserInfo, Arc<CustomError>>;
    async fn refresh(&self, user_id: i64) -> Result<UserInfo, Arc<CustomError>>;
}

impl<T> AuthUsecase for AuthUsecaseImpl<T>
where
    T: UserRepository,
{
    async fn login(&self, login_info: &LoginInfo) -> Result<UserInfo, Arc<CustomError>> {
        login(&self.repository, login_info).await
    }

    async fn refresh(&self, user_id: i64) -> Result<UserInfo, Arc<CustomError>> {
        refresh(&self.repository, user_id).await
    }
}
