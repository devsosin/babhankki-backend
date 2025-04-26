use serde::{Deserialize, Serialize};

use crate::domain::room::entity::QuestionVote;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewQuestionVote {
    answer: i32,
}

impl NewQuestionVote {
    pub fn to_entity(&self, room_id: i32, user_id: i64) -> QuestionVote {
        QuestionVote::new(room_id, user_id, self.answer)
    }
}
