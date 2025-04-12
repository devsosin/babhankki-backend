use std::sync::Arc;

use sqlx::PgPool;

use crate::{domain::profile::entity::Profile, global::errors::CustomError};

pub async fn check_nickname(pool: &PgPool, nickname: &str) -> Result<(), Arc<CustomError>> {
    let nr = sqlx::query_as::<_, Profile>(
        "
        SELECT * FROM tb_profile
        WHERE nickname = $1
        ",
    )
    .bind(nickname)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(CheckNickname {}): {:?}", nickname, &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::NotFound("Nickname".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    });

    if let Ok(_) = nr {
        return Err(Arc::new(CustomError::Duplicated("Nickname".to_string())));
    }

    Ok(())
}
