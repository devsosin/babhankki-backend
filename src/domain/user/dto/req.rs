use serde::{Deserialize, Serialize};

use crate::{domain::user::entity::UpdateUser, global::constants::FieldUpdate};


#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct EditPassword {
    new: String,
    original: String, // password confirm
}

impl EditPassword {
    pub fn new(new: String, original: String) -> Self {
        Self { new, original }
    }

    pub fn get_password(&self) -> &str {
        &self.original
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct EditUser {
    profile_id: Option<i32>,
    password: Option<EditPassword>,
    phone: Option<String>,
    nickname: Option<String>,
}

impl EditUser {
    pub fn new(
        profile_id: Option<i32>,
        password: Option<EditPassword>,
        phone: Option<String>,
        nickname: Option<String>,
    ) -> Self {
        Self {
            profile_id,
            password,
            phone,
            nickname,
        }
    }
    pub fn get_password(&self) -> &Option<EditPassword> {
        &self.password
    }
    pub fn get_phone(&self) -> &Option<String> {
        &self.phone
    }

    pub fn to_update(self) -> UpdateUser {
        let profile_id = match self.profile_id {
            // 프로필 내리기 -> 0이면
            Some(v) if v == 0 => FieldUpdate::SetNone,
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let password: FieldUpdate<String> = match self.password {
            Some(v) => FieldUpdate::Set(v.new),
            None => FieldUpdate::NoChange,
        };
        let phone = match self.phone {
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let nickname = match self.nickname {
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        UpdateUser::new(profile_id, password, phone, nickname)
    }
}
