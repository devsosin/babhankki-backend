use serde::{Deserialize, Serialize};

use crate::domain::room::entity::SelsoQuiz;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewSelsoQuiz {
    answer: String,
}

impl NewSelsoQuiz {
    pub fn to_entity(&self, room_id: i32, user_id: i64) -> SelsoQuiz {
        SelsoQuiz::new(room_id, user_id, self.answer.to_string())
    }
}
