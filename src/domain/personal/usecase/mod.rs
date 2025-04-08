use std::sync::Arc;

use crate::global::errors::CustomError;

use super::{
    dto::{question::request::NewPersonalQuestion, request::NewPersonalTest},
    entity::{PersonalQuestion, PersonalitiesTest},
    repository::PersonalRepository,
};

pub struct PersonalUsecaseImpl<T>
where
    T: PersonalRepository,
{
    repository: T,
}

impl<T> PersonalUsecaseImpl<T>
where
    T: PersonalRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait PersonalUsecase: Send + Sync {
    // reqDto, resDto
    async fn create_question(
        &self,
        new_question: &NewPersonalQuestion,
    ) -> Result<i32, Arc<CustomError>>;

    async fn read_questions(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<PersonalQuestion>, Arc<CustomError>>;
    async fn delete_question(&self, question_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_question(&self, question_id: i32) -> Result<(), Arc<CustomError>>;

    async fn create_test(
        &self,
        user_id: i64,
        new_test: &NewPersonalTest,
    ) -> Result<i64, Arc<CustomError>>;
    async fn read_test(&self, user_id: i64) -> Result<PersonalitiesTest, Arc<CustomError>>;
}

impl<T> PersonalUsecase for PersonalUsecaseImpl<T>
where
    T: PersonalRepository,
{
    async fn create_question(
        &self,
        new_question: &NewPersonalQuestion,
    ) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_test_question(new_question.to_entity())
            .await
    }

    async fn read_questions(
        &self,
        is_active: &Option<bool>,
    ) -> Result<Vec<PersonalQuestion>, Arc<CustomError>> {
        self.repository.get_test_questions(is_active).await
    }

    async fn delete_question(&self, question_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_test_question(question_id).await
    }

    async fn update_question(&self, question_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_test_question(question_id).await
    }

    async fn create_test(
        &self,
        user_id: i64,
        new_review: &NewPersonalTest,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_test(
                new_review.to_test_entity(user_id),
                new_review.to_answer_entities(),
            )
            .await
    }

    async fn read_test(&self, user_id: i64) -> Result<PersonalitiesTest, Arc<CustomError>> {
        self.repository.get_test(user_id).await
    }
}
