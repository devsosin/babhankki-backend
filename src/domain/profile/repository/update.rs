use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    domain::profile::entity::UpdateProfile,
    global::{
        constants::{FieldUpdate, UpdateResult},
        errors::CustomError,
    },
};

fn make_query(index: &mut i32, field_name: &str) -> String {
    *index += 1;
    format!("{} = ${}, ", field_name, index)
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: i64,
    edit_profile: UpdateProfile,
) -> Result<(), Arc<CustomError>> {
    let mut query = r"
        WITH ProfileExists AS (
            SELECT user_id
            FROM tb_profile
            WHERE user_id = $1
        ),"
    .to_string();

    let mut index = 1;

    let mut update_query = r"
        UpdateProfile AS (
            UPDATE tb_profile SET "
        .to_string();

    if let FieldUpdate::Set(_) = edit_profile.get_nickname() {
        update_query.push_str(&make_query(&mut index, "nickname"));
    };
    if let FieldUpdate::Set(_) = edit_profile.get_regions() {
        update_query.push_str(&make_query(&mut index, "regions"));
    };
    if let FieldUpdate::Set(_) = edit_profile.get_image_key() {
        update_query.push_str(&make_query(&mut index, "image_key"));
    };
    if let FieldUpdate::Set(_) = edit_profile.get_mbti() {
        update_query.push_str(&make_query(&mut index, "mbti"));
    };

    if index == 1 {
        return Err(Arc::new(CustomError::NoFieldUpdate("Profile".to_string())));
    }

    query.push_str(
        &(update_query
            + "\n WHERE id = $2
                RETURNING id
            )
            SELECT
                EXISTS (SELECT 1 FROM ProfileExists) AS is_exist,
                true AS is_authorized,
                false AS is_duplicated,
                (SELECT COUNT(*) FROM UpdateProfile) AS update_count;"),
    );

    let mut query_builder = sqlx::query_as::<_, UpdateResult>(&query).bind(user_id);

    if let FieldUpdate::Set(v) = edit_profile.get_nickname() {
        query_builder = query_builder.bind(v);
    }
    if let FieldUpdate::Set(v) = edit_profile.get_regions() {
        query_builder = query_builder.bind(v);
    }
    if let FieldUpdate::Set(v) = edit_profile.get_image_key() {
        query_builder = query_builder.bind(v);
    }
    if let FieldUpdate::Set(v) = edit_profile.get_mbti() {
        query_builder = query_builder.bind(v);
    }

    let result = query_builder.fetch_one(pool).await.map_err(|e| {
        let err_msg = format!("Update(Profile {}): {}", user_id, e);
        tracing::error!("{}", err_msg);

        let err = match e {
            sqlx::Error::Database(_) => CustomError::DatabaseError(e),
            _ => CustomError::Unexpected(e.into()),
        };
        Box::new(err)
    })?;

    if !result.get_exist() {
        return Err(Arc::new(CustomError::NotFound("Profile".to_string())));
    }

    Ok(())
}
