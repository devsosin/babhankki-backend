use serde::{Deserialize, Serialize};

use crate::{
    domain::profile::entity::{Profile, UpdateProfile},
    global::constants::FieldUpdate,
};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewProfile {
    nickname: String,
    regions: String,
}

impl NewProfile {
    pub fn to_entity(&self, user_id: i64) -> Profile {
        Profile::new(user_id, self.nickname.to_string(), self.regions.to_string())
    }

    pub fn get_nickname(&self) -> &str {
        &self.nickname
    }
}

#[derive(Deserialize, Debug, Serialize, Clone, PartialEq)]
pub struct NicknameCheckParam {
    nickname: Option<String>,
}

impl NicknameCheckParam {
    pub fn new(nickname: Option<String>) -> Self {
        Self { nickname }
    }

    pub fn get_nickname(&self) -> &str {
        if let Some(nickname) = &self.nickname {
            return nickname;
        }

        ""
    }
}

#[derive(Deserialize, Debug, Serialize, Clone, PartialEq)]
pub struct EditProfile {
    image_key: Option<String>,
    mbti: Option<String>,
    bigfive: Option<i32>,
}

impl EditProfile {
    pub fn new(image_key: Option<String>, mbti: Option<String>, bigfive: Option<i32>) -> Self {
        Self {
            image_key,
            mbti,
            bigfive,
        }
    }

    pub fn to_update(self) -> UpdateProfile {
        let image_key = match self.image_key {
            // 기본이미지로 변경
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let mbti = match self.mbti {
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let bigfive = match self.bigfive {
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        UpdateProfile::new(image_key, mbti, bigfive)
    }
}
