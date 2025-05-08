use entity::{QuestionResult, RoomResult, SecretResult};
use question::{
    get_list::{get_question_votes, get_questions},
    save::{save_question_vote, save_questions},
};
use secret::{
    get_by_room_id::get_secret,
    get_list::{get_no_heart_secrets, get_secret_hearts, get_unsend_secrets},
    save::{save_secret, save_secret_heart},
    update::update_secret_heart,
};
use selso::{
    get_by_user_id::{get_selso_quiz, get_selso_vote},
    save::{save_selso_quiz, save_selso_vote},
    update::update_selso_quiz,
};
// use message::{delete::delete_message, get_list::get_messages, save::save_message};
use sqlx::PgPool;
use std::sync::Arc;
use update::update_content_room;

mod selso {
    pub mod get_by_user_id;
    pub mod save;
    pub mod update;
}

mod question {
    pub mod get_list;
    pub mod save;
}

mod secret {
    pub mod get_by_room_id;
    pub mod get_list;
    pub mod save;
    pub mod update;
}

mod entity;
mod get_by_id;
mod get_list;
mod save;
mod update;

use super::entity::{Question, QuestionVote, Secret, SecretHeart, SelsoQuiz, SelsoVote};
use crate::global::errors::CustomError;
use get_by_id::get_room_by_id;
use get_list::get_rooms;
use save::save_content_rooms;

pub struct RoomRepoImpl {
    pool: Arc<PgPool>,
}

// pagination struct

pub trait RoomRepository: Send + Sync {
    async fn save_content_rooms(&self) -> Result<Vec<RoomResult>, Arc<CustomError>>;
    async fn get_rooms(&self) -> Result<Vec<RoomResult>, Arc<CustomError>>;
    async fn get_room(&self, user_id: i64, room_id: i32) -> Result<RoomResult, Arc<CustomError>>;
    async fn update_content_room(
        &self,
        room_id: i32,
        content_type: &str,
        content_ids: &Vec<i32>,
    ) -> Result<Vec<i64>, Arc<CustomError>>;

    async fn save_selso_quiz(&self, selso_quiz: SelsoQuiz) -> Result<i64, Arc<CustomError>>;
    async fn update_selso_quiz(&self, user_id: i64, quiz_id: i64) -> Result<(), Arc<CustomError>>;
    async fn get_selso_quiz(
        &self,
        user_id: i64,
        room_id: i32,
        target_id: i64,
    ) -> Result<SelsoQuiz, Arc<CustomError>>;
    async fn save_selso_vote(&self, selso_vote: SelsoVote) -> Result<i64, Arc<CustomError>>;
    async fn get_selso_vote(
        &self,
        user_id: i64,
        quiz_id: i64,
    ) -> Result<SelsoVote, Arc<CustomError>>;

    async fn get_questions(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<Vec<QuestionResult>, Arc<CustomError>>;
    async fn save_question_vote(
        &self,
        question_vote: QuestionVote,
    ) -> Result<i64, Arc<CustomError>>;
    async fn get_question_votes(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<Vec<i32>, Arc<CustomError>>;

    async fn save_secret_heart(
        &self,
        room_id: i32,
        secret_heart: SecretHeart,
    ) -> Result<i64, Arc<CustomError>>;
    async fn get_secret(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<SecretResult, Arc<CustomError>>;
    async fn get_secret_hearts(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<Vec<SecretHeart>, Arc<CustomError>>;
    async fn get_unsend_secrets(&self) -> Result<Vec<SecretHeart>, Arc<CustomError>>;
    async fn get_no_heart_secrets(&self) -> Result<Vec<i64>, Arc<CustomError>>;
    async fn update_secret_heart(&self, secret_heart_id: i64) -> Result<i64, Arc<CustomError>>;
}

impl RoomRepoImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl RoomRepository for RoomRepoImpl {
    async fn save_content_rooms(&self) -> Result<Vec<RoomResult>, Arc<CustomError>> {
        save_content_rooms(&self.pool).await
    }

    async fn get_rooms(&self) -> Result<Vec<RoomResult>, Arc<CustomError>> {
        get_rooms(&self.pool).await
    }

    async fn get_room(&self, user_id: i64, room_id: i32) -> Result<RoomResult, Arc<CustomError>> {
        get_room_by_id(&self.pool, user_id, room_id).await
    }
    async fn update_content_room(
        &self,
        room_id: i32,
        content_type: &str,
        content_ids: &Vec<i32>,
    ) -> Result<Vec<i64>, Arc<CustomError>> {
        let mut transaction = match self.pool.begin().await {
            Ok(tr) => tr,
            Err(e) => return Err(Arc::new(CustomError::DatabaseError(e.into()))),
        };
        let user_ids = update_content_room(&mut transaction, room_id, content_type).await?;

        match content_type {
            "question" => {
                let questions = content_ids
                    .iter()
                    .map(|id| Question::new(room_id, *id))
                    .collect();
                tracing::info!("Questions: {:?}", questions);
                save_questions(&mut transaction, questions).await?;
            }
            "secret" => {
                let secret = Secret::new(room_id, *content_ids.get(0).unwrap());
                save_secret(&mut transaction, secret).await?;
            }
            _ => {
                return Err(Arc::new(CustomError::ValidationError(
                    "Invalid content type".to_string(),
                )));
            }
        }

        transaction.commit().await.map_err(|e| {
            let err_msg = format!("Error(UpdateContentRoom): {:?}", &e);
            tracing::error!("{}", err_msg);
            Arc::new(CustomError::DatabaseError(e.into()))
        })?;

        Ok(user_ids)
    }

    async fn save_selso_quiz(&self, selso_quiz: SelsoQuiz) -> Result<i64, Arc<CustomError>> {
        save_selso_quiz(&self.pool, selso_quiz).await
    }

    async fn update_selso_quiz(&self, user_id: i64, quiz_id: i64) -> Result<(), Arc<CustomError>> {
        update_selso_quiz(&self.pool, user_id, quiz_id).await
    }

    async fn get_selso_quiz(
        &self,
        user_id: i64,
        room_id: i32,
        target_id: i64,
    ) -> Result<SelsoQuiz, Arc<CustomError>> {
        get_selso_quiz(&self.pool, user_id, room_id, target_id).await
    }

    async fn save_selso_vote(&self, selso_vote: SelsoVote) -> Result<i64, Arc<CustomError>> {
        save_selso_vote(&self.pool, selso_vote).await
    }

    async fn get_selso_vote(
        &self,
        user_id: i64,
        quiz_id: i64,
    ) -> Result<SelsoVote, Arc<CustomError>> {
        get_selso_vote(&self.pool, user_id, quiz_id).await
    }

    async fn get_questions(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<Vec<QuestionResult>, Arc<CustomError>> {
        get_questions(&self.pool, user_id, room_id).await
    }

    async fn save_question_vote(
        &self,
        question_vote: QuestionVote,
    ) -> Result<i64, Arc<CustomError>> {
        save_question_vote(&self.pool, question_vote).await
    }

    async fn get_question_votes(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<Vec<i32>, Arc<CustomError>> {
        get_question_votes(&self.pool, user_id, room_id).await
    }

    async fn save_secret_heart(
        &self,
        room_id: i32,
        secret_heart: SecretHeart,
    ) -> Result<i64, Arc<CustomError>> {
        save_secret_heart(&self.pool, room_id, secret_heart).await
    }

    async fn get_secret(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<SecretResult, Arc<CustomError>> {
        get_secret(&self.pool, user_id, room_id).await
    }

    async fn get_secret_hearts(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<Vec<SecretHeart>, Arc<CustomError>> {
        get_secret_hearts(&self.pool, user_id, room_id).await
    }

    async fn get_unsend_secrets(&self) -> Result<Vec<SecretHeart>, Arc<CustomError>> {
        get_unsend_secrets(&self.pool).await
    }

    async fn get_no_heart_secrets(&self) -> Result<Vec<i64>, Arc<CustomError>> {
        get_no_heart_secrets(&self.pool).await
    }

    async fn update_secret_heart(&self, secret_heart_id: i64) -> Result<i64, Arc<CustomError>> {
        update_secret_heart(&self.pool, secret_heart_id).await
    }
}
