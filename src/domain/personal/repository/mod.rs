use get_by_user_id::get_test_by_user_id;
use sqlx::PgPool;
use std::sync::Arc;

use crate::global::errors::CustomError;

use super::entity::{PersonalAnswer, PersonalQuestion, PersonalitiesTest};

use answer::save::save_answers;
use question::{
    delete::delete_question, get_list::get_questions, save::save_question, update::update_question,
};
use save::save_test;

mod question {
    pub mod delete;
    pub mod get_list;
    pub mod save;
    pub mod update;
}

mod answer {
    pub mod save;
}

mod get_by_user_id;
mod save;

pub struct PersonalRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait PersonalRepository: Send + Sync {
    async fn save_test_question(&self, question: PersonalQuestion)
    -> Result<i32, Arc<CustomError>>;
    async fn get_test_questions(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<PersonalQuestion>, Arc<CustomError>>;
    async fn update_test_question(&self, question_id: i32) -> Result<(), Arc<CustomError>>;
    async fn delete_test_question(&self, question_id: i32) -> Result<(), Arc<CustomError>>;

    async fn save_test(
        &self,
        personal_test: PersonalitiesTest,
        answers: Vec<PersonalAnswer>,
    ) -> Result<i64, Arc<CustomError>>;
    async fn get_test(&self, user_id: i64) -> Result<PersonalitiesTest, Arc<CustomError>>;
}

impl PersonalRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl PersonalRepository for PersonalRepoImpl {
    async fn save_test_question(
        &self,
        question: PersonalQuestion,
    ) -> Result<i32, Arc<CustomError>> {
        save_question(&self.pool, question).await
    }

    async fn delete_test_question(&self, question_id: i32) -> Result<(), Arc<CustomError>> {
        delete_question(&self.pool, question_id).await
    }

    async fn get_test_questions(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<PersonalQuestion>, Arc<CustomError>> {
        get_questions(&self.pool, is_active).await
    }

    async fn update_test_question(&self, question_id: i32) -> Result<(), Arc<CustomError>> {
        update_question(&self.pool, question_id).await
    }

    async fn save_test(
        &self,
        personal_test: PersonalitiesTest,
        answers: Vec<PersonalAnswer>,
    ) -> Result<i64, Arc<CustomError>> {
        let mut transaction = match self.pool.begin().await {
            Ok(tr) => tr,
            Err(e) => return Err(Arc::new(CustomError::DatabaseError(e.into()))),
        };
        let test_id = save_test(&mut transaction, personal_test).await?;
        save_answers(&mut transaction, test_id, answers).await?;

        transaction.commit().await.map_err(|e| {
            let err_msg = format!("Error(SaveTest): {:?}", &e);
            tracing::error!("{}", err_msg);
            Arc::new(CustomError::DatabaseError(e.into()))
        })?;

        Ok(test_id)
    }

    async fn get_test(&self, user_id: i64) -> Result<PersonalitiesTest, Arc<CustomError>> {
        get_test_by_user_id(&self.pool, user_id).await
    }
}
