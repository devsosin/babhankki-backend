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
        request::NewMatching,
        response::{MatchingDetail, MatchingResponse},
    },
    repository::MatchingRepository,
};

pub struct MatchingUsecaseImpl<T>
where
    T: MatchingRepository,
{
    repository: T,
}

impl<T> MatchingUsecaseImpl<T>
where
    T: MatchingRepository,
{
    pub fn new(repository: T) -> Self {
        Self { repository }
    }
}

pub trait MatchingUsecase: Send + Sync {
    async fn create_matching(&self, new_matching: &NewMatching) -> Result<i32, Arc<CustomError>>;
    async fn read_matchings_with_month(
        &self,
        user_id: i64,
        ym: &str,
    ) -> Result<Vec<MatchingResponse>, Arc<CustomError>>;
    async fn read_matchings(&self, user_id: i64)
    -> Result<Vec<MatchingResponse>, Arc<CustomError>>;
    async fn read_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<MatchingDetail, Arc<CustomError>>;
    async fn finish_matching(
        &self,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>>;

    async fn create_group(
        &self,
        user_id: i64,
        matching_id: i32,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<i64, Arc<CustomError>>;
    async fn delete_group(
        &self,
        user_id: i64,
        matching_id: i32,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>>;
    async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;

    async fn get_nearby_matching(&self, user_id: i64) -> Result<MatchingDetail, Arc<CustomError>>;
}

impl<T> MatchingUsecase for MatchingUsecaseImpl<T>
where
    T: MatchingRepository,
{
    async fn create_matching(&self, new_matching: &NewMatching) -> Result<i32, Arc<CustomError>> {
        self.repository
            .save_matching(new_matching.to_entity())
            .await
    }

    async fn read_matchings_with_month(
        &self,
        user_id: i64,
        ym: &str,
    ) -> Result<Vec<MatchingResponse>, Arc<CustomError>> {
        let matchings = self
            .repository
            .get_matchings_with_month(user_id, ym)
            .await
            .unwrap()
            .iter()
            .map(|m| m.to_response())
            .collect::<Vec<MatchingResponse>>();

        Ok(matchings)
    }

    async fn read_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<MatchingDetail, Arc<CustomError>> {
        match self.repository.get_matching(user_id, matching_id).await {
            Ok(matching_result) => {
                let rst = Some(matching_result.get_restaurant());
                let review = matching_result.get_review();

                return Ok(MatchingDetail::from_matching(
                    matching_result.get_id() as i64,
                    matching_result.get_status(),
                    matching_result.get_target_dt(),
                    rst,
                    None,
                    review,
                ));
            }

            Err(e) => Err(e),
        }?;

        Ok(MatchingDetail::new())
    }

    async fn create_group(
        &self,
        user_id: i64,
        matching_id: i32,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<i64, Arc<CustomError>> {
        let (id, user_ids) = self.repository.save_group(user_id, matching_id).await?;

        if user_ids.len() == 5 {
            // 푸시알림 발송할 대상 = 그룹 멤버들
            let new_notification = NewNotification::new("CONFIRM".to_string(), "abcde".to_string());

            tracing::info!("확정 푸시 알림 발송 대상: {:?}", user_ids);
            // 푸시 알림 발송
            let _ = noti_service
                .create_notifications(user_ids, &new_notification, access_token)
                .await;
        }

        Ok(id)
    }

    async fn delete_group(
        &self,
        user_id: i64,
        matching_id: i32,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>> {
        self.repository.delete_group(user_id, matching_id).await?;

        // 룸 생성여부 체크, 유저 수 확인?
        if false {
            // 푸시알림 발송할 대상 = 음..? (선호지역 체크?)
            let new_notification = NewNotification::new("SEAT".to_string(), "abcde".to_string());

            let user_ids = Vec::new();
            tracing::info!("확정 푸시 알림 발송 대상: {:?}", user_ids);
            // 푸시 알림 발송
            let _ = noti_service
                .create_notifications(user_ids, &new_notification, access_token)
                .await;
        }

        Ok(())
    }

    async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_group(user_id, matching_id).await
    }

    async fn get_nearby_matching(&self, user_id: i64) -> Result<MatchingDetail, Arc<CustomError>> {
        let matching_result = self.repository.get_near_matching(user_id).await?;

        return Ok(MatchingDetail::from_matching(
            matching_result.get_id() as i64,
            matching_result.get_status(),
            matching_result.get_target_dt(),
            Some(matching_result.get_restaurant()),
            matching_result.get_room(),
            None,
        ));
    }

    async fn read_matchings(
        &self,
        user_id: i64,
    ) -> Result<Vec<MatchingResponse>, Arc<CustomError>> {
        let matchings = self
            .repository
            .get_matchings(user_id)
            .await
            .unwrap()
            .iter()
            .map(|m| m.to_response())
            .collect::<Vec<MatchingResponse>>();

        Ok(matchings)
    }

    async fn finish_matching(
        &self,
        noti_service: &NotificationUsecaseImpl<NotificationRepoImpl>,
        access_token: &str,
    ) -> Result<(), Arc<CustomError>> {
        let user_ids = self.repository.finish_matching().await?;

        if false {
            // 푸시알림 발송할 대상 = 매칭 참여자들
            let new_notification = NewNotification::new("FINISH".to_string(), "abcde".to_string());

            // 푸시 알림 발송
            let _ = noti_service
                .create_notifications(user_ids, &new_notification, access_token)
                .await;
        }

        Ok(())
    }
}
