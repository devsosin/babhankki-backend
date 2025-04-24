use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::content::entity::Content, global::errors::CustomError};

pub async fn save_content(pool: &PgPool, content: Content) -> Result<i32, Arc<CustomError>> {
    let result = sqlx::query(
        "INSERT INTO tb_content (content_type, question) 
            VALUES ($1, $2)
            ON CONFLICT (question) DO NOTHING
            RETURNING id;
    ",
    )
    .bind(content.get_content_type())
    .bind(content.get_question())
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = format!("Error(SaveContent): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("Content".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
