use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::room::entity::SecretHeart, global::errors::CustomError};

pub async fn get_secret_hearts(
    pool: &PgPool,
    user_id: i64,
    room_id: i32,
) -> Result<Vec<SecretHeart>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, SecretHeart>(
        "
        WITH SecretExists AS (
            SELECT s.id
            FROM tb_secret s
                JOIN tb_room r ON r.id = s.room_id AND r.id = $2
                JOIN tb_matching m ON m.id = r.matching_id
                JOIN tb_group g ON m.id = g.matching_id AND g.user_id = $1
        )
        SELECT *
        FROM tb_secret_heart
        WHERE secret_id = (SELECT id FROM SecretExists)
            AND target_id = $1
            AND is_send = true",
    )
    .bind(user_id)
    .bind(room_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetSecretHearts): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("SecretHearts".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}

pub async fn get_unsend_secrets(pool: &PgPool) -> Result<Vec<SecretHeart>, Arc<CustomError>> {
    let rows = sqlx::query_as::<_, SecretHeart>(
        "
        SELECT *
        FROM tb_secret_heart
        WHERE is_send = false",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetUnsendSecrets): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("UnsendSecrets".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows)
}

pub async fn get_no_heart_secrets(pool: &PgPool) -> Result<Vec<i64>, Arc<CustomError>> {
    let rows = sqlx::query(
        "
        SELECT g.user_id
        FROM tb_group g
            JOIN tb_matching m ON m.id = g.matching_id
            JOIN tb_room r ON m.id = r.matching_id
            JOIN tb_secret s ON r.id = s.room_id
            LEFT JOIN tb_secret_heart sh ON s.id = sh.secret_id AND sh.target_id = g.user_id
        WHERE m.target_dt >= NOW()
            AND sh.id IS NULL
        ",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(GetNoHeartSecrets): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::ValidationError("NoHeartSecrets".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };

        Arc::new(err)
    })?;

    Ok(rows.iter().map(|r| r.get("user_id")).collect())
}
