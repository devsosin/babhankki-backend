use std::sync::Arc;

use sqlx::{Executor, PgPool, Postgres, Row, Transaction};

use crate::{
    domain::room::entity::{Secret, SecretHeart},
    global::errors::CustomError,
};

pub async fn save_secret(
    transaction: &mut Transaction<'_, Postgres>,
    secret: Secret,
) -> Result<i64, Arc<CustomError>> {
    let query = sqlx::query(
        r#"
        INSERT INTO tb_secret(room_id, content_id) 
            VALUES ($1, $2)
            RETURNING id
    "#,
    )
    .bind(secret.get_room_id())
    .bind(secret.get_content_id());

    let result = transaction.fetch_one(query).await.map_err(|e| {
        let err_msg = format!("Save(Secret): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}

pub async fn save_secret_heart(
    pool: &PgPool,
    room_id: i32,
    secret_heart: SecretHeart,
) -> Result<i64, Arc<CustomError>> {
    // target_id가 group에 존재해야함
    let result = sqlx::query(
        r#"
        WITH AuthorityCheck AS (
            SELECT 1 
            FROM tb_group
            WHERE user_id = $3 
                AND matching_id = (SELECT matching_id FROM tb_room WHERE id = $1)
        )
        INSERT INTO tb_secret_heart(secret_id, user_id, target_id, appeal, reason) 
            SELECT $2, $3, $4, $5, $6
            FROM AuthorityCheck
            RETURNING id
    "#,
    )
    .bind(room_id)
    .bind(secret_heart.get_secret_id())
    .bind(secret_heart.get_user_id())
    .bind(secret_heart.get_target_id())
    .bind(secret_heart.get_appeal())
    .bind(secret_heart.get_reason())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Save(SecretHeart): {:?}", e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
