use std::{str::FromStr, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::global::errors::CustomError;


#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LoginType {
    Email,
    Google,
    Naver,
    Kakao,
    Meta,
}

impl FromStr for LoginType {
    type Err = Arc<CustomError>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "google" => Ok(LoginType::Google),
            "meta" => Ok(LoginType::Meta),
            "email" => Ok(LoginType::Email),
            "kakao" => Ok(LoginType::Kakao),
            "naver" => Ok(LoginType::Naver),
            _ => Err(Arc::new(CustomError::ValidationError(
                "LoginType".to_string(),
            ))),
        }
    }
}

impl ToString for LoginType {
    fn to_string(&self) -> String {
        match self {
            LoginType::Email => "email".to_string(),
            LoginType::Google => "google".to_string(),
            LoginType::Naver => "naver".to_string(),
            LoginType::Kakao => "kakao".to_string(),
            LoginType::Meta => "meta".to_string(),
        }
    }
}