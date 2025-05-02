use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    domain::profile::entity::{Profile, UpdateProfile},
    global::constants::FieldUpdate,
};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewProfile {
    #[validate(length(min = 2))]
    nickname: String,
    #[validate(length(min = 1))]
    regions: String,
    #[validate(length(equal = 4))]
    mbti: String,
    #[validate(length(equal = 5))]
    proof_key: String,
}

impl NewProfile {
    pub fn to_entity(&self, user_id: i64) -> Profile {
        Profile::new(
            user_id,
            self.nickname.to_string(),
            self.regions.to_string(),
            self.mbti.to_string(),
            self.proof_key.to_string(),
        )
    }

    pub fn get_nickname(&self) -> &str {
        &self.nickname
    }
}

#[derive(Deserialize, Debug, Serialize, Clone, PartialEq, Validate)]
pub struct NicknameCheckParam {
    #[validate(length(min = 4))]
    nickname: Option<String>,
}

impl NicknameCheckParam {
    pub fn get_nickname(&self) -> &str {
        if let Some(nickname) = &self.nickname {
            return nickname;
        }

        ""
    }
}

#[derive(Deserialize, Debug, Serialize, Clone, PartialEq)]
pub struct EditProfile {
    nickname: Option<String>,
    regions: Option<String>,
    image_key: Option<String>,
    mbti: Option<String>,
}

impl EditProfile {
    pub fn to_update(self) -> UpdateProfile {
        let nickname = match self.nickname {
            // 기본이미지로 변경
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let regions = match self.regions {
            // 기본이미지로 변경
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let image_key = match self.image_key {
            // 기본이미지로 변경
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let mbti = match self.mbti {
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        UpdateProfile::new(nickname, regions, image_key, mbti)
    }
}
