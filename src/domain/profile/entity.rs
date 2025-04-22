use serde::{Deserialize, Serialize};

use crate::global::constants::FieldUpdate;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Profile {
    user_id: i64,
    nickname: String,
    regions: String,
    image_key: Option<String>,
    proof_key: String,
    mbti: String,
    score: i32,
}

impl Profile {
    pub fn new(
        user_id: i64,
        nickname: String,
        regions: String,
        mbti: String,
        proof_key: String,
    ) -> Self {
        Self {
            user_id,
            nickname,
            regions,
            image_key: None, // DefaultImage
            proof_key,
            mbti: mbti,
            score: 50,
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_nickname(&self) -> &str {
        &self.nickname
    }

    pub fn get_regions(&self) -> &str {
        &self.regions
    }

    pub fn get_image_key(&self) -> &Option<String> {
        &self.image_key
    }

    pub fn get_proof_key(&self) -> &str {
        &self.proof_key
    }

    pub fn get_mbti(&self) -> &str {
        &self.mbti
    }

    pub fn get_score(&self) -> i32 {
        self.score
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct UpdateProfile {
    nickname: FieldUpdate<String>,
    regions: FieldUpdate<String>,
    image_key: FieldUpdate<String>,
    mbti: FieldUpdate<String>,
}

impl UpdateProfile {
    pub fn new(
        nickname: FieldUpdate<String>,
        regions: FieldUpdate<String>,
        image_key: FieldUpdate<String>,
        mbti: FieldUpdate<String>,
    ) -> Self {
        Self {
            nickname,
            regions,
            image_key,
            mbti,
        }
    }

    pub fn get_nickname(&self) -> &FieldUpdate<String> {
        &self.nickname
    }
    pub fn get_regions(&self) -> &FieldUpdate<String> {
        &self.regions
    }
    pub fn get_image_key(&self) -> &FieldUpdate<String> {
        &self.image_key
    }
    pub fn get_mbti(&self) -> &FieldUpdate<String> {
        &self.mbti
    }
}
