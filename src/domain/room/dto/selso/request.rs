use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::domain::room::entity::{SelsoQuiz, SelsoVote};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewSelsoQuiz {
    answer: HashMap<String, bool>,
}

impl NewSelsoQuiz {
    pub fn to_entity(&self, room_id: i32, user_id: i64) -> SelsoQuiz {
        SelsoQuiz::new(room_id, user_id, self.answer.clone())
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewSelsoVote {
    answer: String, // 음..이거 순서 어떻게 알고?..?
}

impl NewSelsoVote {
    pub fn to_entity(&self, quiz_id: i64, user_id: i64) -> SelsoVote {
        SelsoVote::new(quiz_id, user_id, self.answer.clone())
    }
}
