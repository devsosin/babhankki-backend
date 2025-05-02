use std::sync::Arc;

use crate::{
    domain::user::{dto::response::UserInfo, repository::UserRepository},
    global::errors::CustomError,
};

pub async fn refresh<T>(repository: &T, user_id: i64) -> Result<UserInfo, Arc<CustomError>>
where
    T: UserRepository,
{
    Ok(repository.get_by_id(user_id).await?.to_info(false))
}
