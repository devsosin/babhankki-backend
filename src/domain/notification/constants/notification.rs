use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::global::errors::CustomError;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum NotificationType {
    // 컨텐츠룸 마감
    FINISH,
    // 모임 시작
    OPEN,
    // {} 컨텐츠 시작
    CONTENT(String), // 에피타이저, 메인디시, 디저트 (db에 같이 관리?)
    // 매칭 확정
    CONFIRM,
    // 빈자리 알림
    SEAT,
    // 비밀속마음
    HEART,
    NO_HEART,
}

impl FromStr for NotificationType {
    type Err = CustomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "finish" => Ok(NotificationType::FINISH),
            "open" => Ok(NotificationType::OPEN),
            // "content_appetizer" => Ok(NotificationType::CONTENT("애피타이저".to_string())),
            "content_maindish" => Ok(NotificationType::CONTENT("메인디시".to_string())),
            "content_dessert" => Ok(NotificationType::CONTENT("디저트".to_string())),
            "confirm" => Ok(NotificationType::CONFIRM),
            "seat" => Ok(NotificationType::SEAT),
            "heart" => Ok(NotificationType::HEART),
            "no_heart" => Ok(NotificationType::NO_HEART),
            _ => Err(CustomError::ValidationError("NotificationType".to_string())),
        }
    }
}

impl NotificationType {
    pub fn get_title(&self) -> String {
        // language
        match self {
            NotificationType::FINISH => "컨텐츠룸 마감".to_string(),
            NotificationType::OPEN => "모임 & 에피타이저 컨텐츠 시작".to_string(),
            NotificationType::CONTENT(s) => format!("{} 컨텐츠 시작", s),
            NotificationType::CONFIRM => "매칭 확정".to_string(),
            NotificationType::SEAT => "빈자림 알림".to_string(),
            NotificationType::HEART => "비밀투표".to_string(),
            NotificationType::NO_HEART => "비밀투표".to_string(),
        }
    }

    pub fn get_content(&self) -> String {
        // language
        match self {
            NotificationType::FINISH => {
                "컨텐츠룸이 마감됐어요. 오늘 모임은 어떠셨나요?".to_string()
            }
            NotificationType::OPEN => {
                "모임이 시작됐어요. 에피타이저 컨텐츠를 즐겨보세요!".to_string()
            }
            NotificationType::CONTENT(s) => {
                format!("다음 컨텐츠가 오픈됐어요. {} 컨텐츠를 즐겨보세요!", s)
            }
            NotificationType::CONFIRM => "모임이 확정됐어요. 목요일 오후 7시에 만나요!".to_string(),
            NotificationType::SEAT => {
                "퀵테이블 자리가 생겼어요. 선착순으로 신청하세요!".to_string()
            }
            NotificationType::HEART => "비밀 투표가 도착했어요. 확인해보세요".to_string(),
            NotificationType::NO_HEART => "아쉽지만 나를 선택한 사람이 없어요.".to_string(),
        }
    }

    pub fn get_link(&self) -> String {
        match self {
            NotificationType::FINISH => "/meeting",
            NotificationType::OPEN => "/",
            NotificationType::CONTENT(_) => "/room",
            NotificationType::CONFIRM => "/meeting",
            NotificationType::SEAT => "/matching",
            NotificationType::HEART => "/room/secret",
            NotificationType::NO_HEART => "/room/secret",
        }
        .to_string()
    }
}
