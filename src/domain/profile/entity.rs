use serde::{Deserialize, Serialize};

use crate::global::constants::FieldUpdate;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone)]
pub struct Profile {
    user_id: i64,
    image_key: String,
    mbti: String,
    bigfive: i32,
    score: i32,
}

impl Profile {
    pub fn new(user_id: i64, image_key: String, mbti: String, bigfive: i32, score: i32) -> Self {
        Self {
            user_id,
            image_key, // DefaultImage
            mbti,
            bigfive,
            score, // 50 ?
        }
    }

    pub fn get_user_id(&self) -> i64 {
        self.user_id
    }

    pub fn get_image_key(&self) -> &str {
        &self.image_key
    }

    pub fn get_mbti(&self) -> &str {
        &self.mbti
    }

    pub fn get_bigfive(&self) -> i32 {
        self.bigfive
    }

    pub fn get_score(&self) -> i32 {
        self.score
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct UpdateProfile {
    image_key: FieldUpdate<String>,
    mbti: FieldUpdate<String>,
    bigfive: FieldUpdate<i32>,
}

impl UpdateProfile {
    pub fn new(
        image_key: FieldUpdate<String>,
        mbti: FieldUpdate<String>,
        bigfive: FieldUpdate<i32>,
    ) -> Self {
        Self {
            image_key,
            mbti,
            bigfive,
        }
    }

    pub fn get_image_key(&self) -> &FieldUpdate<String> {
        &self.image_key
    }
    pub fn get_mbti(&self) -> &FieldUpdate<String> {
        &self.mbti
    }
    pub fn get_bigfive(&self) -> &FieldUpdate<i32> {
        &self.bigfive
    }
}
