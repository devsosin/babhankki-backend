use std::sync::Arc;

use chrono::{NaiveTime, Utc};

use crate::global::errors::CustomError;

use super::{
    dto::{
        group::response::GroupMemberResponse,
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

    async fn create_group(&self, user_id: i64, matching_id: i32) -> Result<i64, Arc<CustomError>>;
    async fn delete_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;
    async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>>;
    async fn get_group_members(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<Vec<GroupMemberResponse>, Arc<CustomError>>;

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
            .map(|m| {
                MatchingResponse::from_matching(
                    m.get_id() as i64,
                    m.get_status(),
                    m.get_target_dt(),
                    m.is_participated(),
                    m.get_restaurant(),
                )
            })
            .collect::<Vec<MatchingResponse>>();

        // 결과값 정렬 되는지 확인
        // matchings.sort_by(|a, b| a.get_target_dt().cmp(&b.get_target_dt()));

        Ok(matchings)
    }

    async fn read_matching(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<MatchingDetail, Arc<CustomError>> {
        match self.repository.get_matching(user_id, matching_id).await {
            Ok(matching_result) => {
                // 해당 날짜 아니면 식당 공개 x
                let mut rst = matching_result.get_restaurant();
                if Utc::now().date_naive() < matching_result.get_target_dt() {
                    rst = None;
                }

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

    async fn create_group(&self, user_id: i64, matching_id: i32) -> Result<i64, Arc<CustomError>> {
        self.repository.save_group(user_id, matching_id).await
    }

    async fn delete_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.delete_group(user_id, matching_id).await
    }

    async fn update_group(&self, user_id: i64, matching_id: i32) -> Result<(), Arc<CustomError>> {
        self.repository.update_group(user_id, matching_id).await
    }

    async fn get_group_members(
        &self,
        user_id: i64,
        matching_id: i32,
    ) -> Result<Vec<GroupMemberResponse>, Arc<CustomError>> {
        let members = self
            .repository
            .get_group_members(user_id, matching_id)
            .await?
            .iter()
            .map(|r| r.to_response())
            .collect();

        Ok(members)
    }

    async fn get_nearby_matching(&self, user_id: i64) -> Result<MatchingDetail, Arc<CustomError>> {
        let matching_result = self.repository.get_near_matching(user_id).await?;
        // 해당 날짜 해당 시간 전까지 채팅방 공개 X -> 이건 어차피 백오피스에서 생성을 당일날 진행할 것으로 예상
        // 만약 다음날 조회..한다면?은 안될듯 어차피 target_dt보다 현재 날짜 우선
        let mut chatroom = matching_result.get_chatroom();
        if Utc::now().time() < NaiveTime::from_hms_milli_opt(6, 30, 0, 1_000).unwrap() {
            chatroom = None;
        }

        return Ok(MatchingDetail::from_matching(
            matching_result.get_id() as i64,
            matching_result.get_status(),
            matching_result.get_target_dt(),
            matching_result.get_restaurant(),
            chatroom,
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
            .map(|m| {
                MatchingResponse::from_matching(
                    m.get_id() as i64,
                    m.get_status(),
                    m.get_target_dt(),
                    m.is_participated(),
                    m.get_restaurant(),
                )
            })
            .collect::<Vec<MatchingResponse>>();

        Ok(matchings)
    }
}
