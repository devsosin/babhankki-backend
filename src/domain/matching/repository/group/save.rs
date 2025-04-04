use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{domain::matching::entity::MatchingGroup, global::errors::CustomError};

pub async fn save_groups(
    pool: &PgPool,
    groups: Vec<MatchingGroup>,
) -> Result<Vec<i64>, Arc<CustomError>> {
    let mut param_vec: Vec<String> = Vec::new();
    for i in 0..groups.len() {
        param_vec.push(format!("(${}, ${})", i * 2 + 1, (i + 1) * 2));
    }

    let query = format!(
        "INSERT INTO tb_matching_group (user_id, matching_id) 
            VALUES {}
            RETURNING id;
    ",
        param_vec.join(", ").as_str()
    );

    let mut query_builder = sqlx::query(&query);

    for group in groups {
        query_builder = query_builder.bind(group.get_user_id());
        query_builder = query_builder.bind(group.get_matching_id());
    }

    let result = query_builder.fetch_one(pool).await.map_err(|e| {
        let err_msg = format!("Error(SaveMatchingGroup): {:?}", &e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            sqlx::Error::RowNotFound => CustomError::Duplicated("MatchingGroup".to_string()),
            _ => CustomError::Unexpected(e.into()),
        };
        Arc::new(err)
    })?;

    let id = result.get("id");
    Ok(id)
}
