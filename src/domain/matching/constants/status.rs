use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::global::errors::CustomError;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub enum MatchingStatus {
    NONE,
    WAIT,    // 확정 전
    CONFIRM, // 확정
    OPEN,    // 사전 채팅방 생성
    FINISH,  // 종료
}

impl FromStr for MatchingStatus {
    type Err = CustomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "wait" => Ok(MatchingStatus::WAIT),
            "confirm" => Ok(MatchingStatus::CONFIRM),
            "open" => Ok(MatchingStatus::OPEN),
            "finish" => Ok(MatchingStatus::FINISH),
            _ => Err(CustomError::ValidationError("MatchingStatus".to_string())),
        }
    }
}

impl ToString for MatchingStatus {
    fn to_string(&self) -> String {
        match self {
            MatchingStatus::NONE => "none".to_string(),
            MatchingStatus::WAIT => "wait".to_string(),
            MatchingStatus::CONFIRM => "confirm".to_string(),
            MatchingStatus::OPEN => "open".to_string(),
            MatchingStatus::FINISH => "finish".to_string(),
        }
    }
}
