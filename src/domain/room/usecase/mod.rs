use std::sync::Arc;

use crate::{
    domain::notification::{
        dto::request::NewNotification,
        repository::NotificationRepoImpl,
        usecase::{NotificationUsecase, NotificationUsecaseImpl},
    },
    global::errors::CustomError,
};

use super::{
    dto::{
        question::{
            request::NewQuestionVote,
            response::{QuestionResponse, QuestionVoteResponse},
        },
        request::UpdateRoomRequest,
        response::RoomResponse,
        secret::{request::NewSecretHeart, response::SecretResponse},
        selso::request::{NewSelsoQuiz, NewSelsoVote},
    },
    entity::{SecretHeart, SelsoQuiz, SelsoVote},
    repository::RoomRepository,
};

pub struct RoomUsecaseImpl<T>
where
    T: RoomRepository,
{
    repository: T,
}

impl<T> RoomUsecaseImpl<T>
where
    T: RoomRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait RoomUsecase: Send + Sync {
    async fn create_rooms(
        &self,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<Vec<i32>, Arc<CustomError>>;
    async fn read_rooms(&self) -> Result<Vec<RoomResponse>, Arc<CustomError>>;
    async fn read_room(&self, user_id: i64, room_id: i32)
    -> Result<RoomResponse, Arc<CustomError>>;
    async fn update_content_room(
        &self,
        room_id: i32,
        update_room_req: &UpdateRoomRequest,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>>;

    async fn create_selso_quiz(
        &self,
        user_id: i64,
        room_id: i32,
        new_selso_quiz: &NewSelsoQuiz,
    ) -> Result<i64, Arc<CustomError>>;
    async fn update_selso_quiz(&self, user_id: i64, quiz_id: i64) -> Result<(), Arc<CustomError>>;
    async fn read_selso_quiz(
        &self,
        user_id: i64,
        room_id: i32,
        target_id: i64,
    ) -> Result<SelsoQuiz, Arc<CustomError>>;

    async fn create_selso_vote(
        &self,
        user_id: i64,
        quiz_id: i64,
        new_selso_vote: &NewSelsoVote,
    ) -> Result<i64, Arc<CustomError>>;
    async fn read_selso_vote(
        &self,
        user_id: i64,
        quiz_id: i64,
    ) -> Result<SelsoVote, Arc<CustomError>>;

    async fn read_questions(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<QuestionResponse, Arc<CustomError>>;
    async fn create_question_vote(
        &self,
        user_id: i64,
        room_id: i32,
        new_question_vote: &NewQuestionVote,
    ) -> Result<i64, Arc<CustomError>>;
    async fn read_question_votes(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<QuestionVoteResponse, Arc<CustomError>>;

    async fn create_secret_heart(
        &self,
        user_id: i64,
        room_id: i32,
        secret_id: i64,
        new_secret_heart: &NewSecretHeart,
    ) -> Result<i64, Arc<CustomError>>;
    async fn read_secret(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<SecretResponse, Arc<CustomError>>;
    async fn read_secret_hearts(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<Vec<SecretHeart>, Arc<CustomError>>;
    async fn read_unsend_secrets(&self) -> Result<Vec<SecretHeart>, Arc<CustomError>>;
    async fn read_no_hearts_secrets(&self) -> Result<Vec<i64>, Arc<CustomError>>;
    async fn send_secret_heart(
        &self,
        secret_heart_id: i64,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>>;
    async fn send_no_heart(
        &self,
        user_id: i64,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>>;
}

impl<T> RoomUsecase for RoomUsecaseImpl<T>
where
    T: RoomRepository,
{
    async fn create_rooms(
        &self,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<Vec<i32>, Arc<CustomError>> {
        let results = self.repository.save_content_rooms().await?;
        // 유저 목록 반환받기

        let mut user_ids: Vec<i64> = vec![];
        for result in &results {
            for user_id in result.get_user_ids() {
                user_ids.push(user_id);
            }
        }

        // 푸시 알림 발송
        tracing::info!("[푸시] 알림 발송 - 컨텐츠룸 오픈");
        if true {
            // 푸시알림 발송할 대상 = 그룹 멤버들
            let new_notification = NewNotification::new("OPEN".to_string(), "abcde".to_string());
            tracing::info!("확정 푸시 알림 발송 대상: {:?}", user_ids);
            let _ = noti_service
                .create_notifications(user_ids, &new_notification, access_token)
                .await;
        }

        Ok(results.iter().map(|r| r.get_id()).collect())
    }

    async fn read_rooms(&self) -> Result<Vec<RoomResponse>, Arc<CustomError>> {
        Ok(self
            .repository
            .get_rooms()
            .await?
            .iter()
            .map(|r| r.to_reponse())
            .collect())
    }

    async fn read_room(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<RoomResponse, Arc<CustomError>> {
        Ok(self
            .repository
            .get_room(user_id, room_id)
            .await?
            .to_reponse())
    }

    async fn update_content_room(
        &self,
        room_id: i32,
        update_room_req: &UpdateRoomRequest,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>> {
        match update_room_req.get_content_type() {
            "question" => {
                if update_room_req.get_contents().len() > 5 {
                    return Err(Arc::new(CustomError::ValidationError(
                        "Invalid contents".to_string(),
                    )));
                }
            }
            "secret" => {
                if update_room_req.get_contents().len() > 1 {
                    return Err(Arc::new(CustomError::ValidationError(
                        "Invalid contents".to_string(),
                    )));
                }
            }
            _ => {
                return Err(Arc::new(CustomError::ValidationError(
                    "Invalid content type".to_string(),
                )));
            }
        }
        let user_ids = self
            .repository
            .update_content_room(
                room_id,
                update_room_req.get_content_type(),
                &update_room_req.get_content_ids(),
            )
            .await?;

        // 푸시 알림 발송
        tracing::info!("[푸시] 알림 발송 - 컨텐츠 추가");
        if true {
            // 푸시알림 발송할 대상 = 그룹 멤버들
            let mut content_type = String::new();
            if update_room_req.get_content_type().eq("question") {
                content_type = "MAINDISH".to_string()
            } else {
                content_type = "DESSERT".to_string()
            }

            let new_notification =
                NewNotification::new(format!("CONTENT_{}", content_type), "abcde".to_string());

            // 푸시 알림 발송
            let _ = noti_service
                .create_notifications(user_ids, &new_notification, access_token)
                .await;
        }

        Ok(())
    }

    async fn create_selso_quiz(
        &self,
        user_id: i64,
        room_id: i32,
        new_selso_quiz: &NewSelsoQuiz,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_selso_quiz(new_selso_quiz.to_entity(room_id, user_id))
            .await
    }

    async fn update_selso_quiz(&self, user_id: i64, quiz_id: i64) -> Result<(), Arc<CustomError>> {
        self.repository.update_selso_quiz(user_id, quiz_id).await
    }

    async fn read_selso_quiz(
        &self,
        user_id: i64,
        room_id: i32,
        target_id: i64,
    ) -> Result<SelsoQuiz, Arc<CustomError>> {
        let mut quiz = self
            .repository
            .get_selso_quiz(user_id, room_id, target_id)
            .await?;

        if user_id != target_id && !quiz.get_is_open().unwrap_or(false) {
            quiz.set_answer_secret();
        }

        Ok(quiz)
    }

    async fn create_selso_vote(
        &self,
        user_id: i64,
        quiz_id: i64,
        new_selso_vote: &NewSelsoVote,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_selso_vote(new_selso_vote.to_entity(quiz_id, user_id))
            .await
    }

    async fn read_selso_vote(
        &self,
        user_id: i64,
        quiz_id: i64,
    ) -> Result<SelsoVote, Arc<CustomError>> {
        self.repository.get_selso_vote(user_id, quiz_id).await
    }

    async fn read_questions(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<QuestionResponse, Arc<CustomError>> {
        let questions = self
            .repository
            .get_questions(user_id, room_id)
            .await?
            .iter()
            .map(|q| q.to_response())
            .collect();

        Ok(QuestionResponse::new(questions))
    }
    async fn create_question_vote(
        &self,
        user_id: i64,
        room_id: i32,
        new_question_vote: &NewQuestionVote,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_question_vote(new_question_vote.to_entity(room_id, user_id))
            .await
    }

    async fn read_question_votes(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<QuestionVoteResponse, Arc<CustomError>> {
        let answers = self.repository.get_question_votes(user_id, room_id).await?;

        Ok(QuestionVoteResponse::new(answers))
    }

    async fn create_secret_heart(
        &self,
        user_id: i64,
        room_id: i32,
        secret_id: i64,
        new_secret_heart: &NewSecretHeart,
    ) -> Result<i64, Arc<CustomError>> {
        self.repository
            .save_secret_heart(room_id, new_secret_heart.to_entity(secret_id, user_id))
            .await
    }

    async fn read_secret(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<SecretResponse, Arc<CustomError>> {
        Ok(self
            .repository
            .get_secret(user_id, room_id)
            .await?
            .to_response())
    }

    async fn read_secret_hearts(
        &self,
        user_id: i64,
        room_id: i32,
    ) -> Result<Vec<SecretHeart>, Arc<CustomError>> {
        self.repository.get_secret_hearts(user_id, room_id).await
    }

    async fn read_unsend_secrets(&self) -> Result<Vec<SecretHeart>, Arc<CustomError>> {
        self.repository.get_unsend_secrets().await
    }

    async fn read_no_hearts_secrets(&self) -> Result<Vec<i64>, Arc<CustomError>> {
        self.repository.get_no_heart_secrets().await
    }

    async fn send_secret_heart(
        &self,
        secret_heart_id: i64,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>> {
        // target_id 받아서 처리
        let target_id = self.repository.update_secret_heart(secret_heart_id).await?;

        // 푸시알림 발송
        tracing::info!("[푸시] 알림 발송 - 비밀속마음");
        if true {
            let new_notification = NewNotification::new("HEART".to_string(), "abcde".to_string());

            // 푸시 알림 발송
            let _ = noti_service
                .create_notifications(vec![target_id], &new_notification, access_token)
                .await;
        }

        Ok(())
    }

    async fn send_no_heart(
        &self,
        user_id: i64,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>> {
        // 푸시알림 발송
        tracing::info!("[푸시] 알림 발송 - 비밀속마음 없음 대상: {}", user_id);
        if true {
            let new_notification =
                NewNotification::new("NO_HEART".to_string(), "abcde".to_string());

            // 푸시 알림 발송
            let _ = noti_service
                .create_notifications(vec![user_id], &new_notification, access_token)
                .await;
        }
        Ok(())
    }
}
