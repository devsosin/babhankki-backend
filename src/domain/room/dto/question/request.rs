use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::room::entity::QuestionVote;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewQuestionVote {
    #[validate(range(min = 1, max = 5))]
    answer: i32,
}

impl NewQuestionVote {
    pub fn to_entity(&self, room_id: i32, user_id: i64) -> QuestionVote {
        QuestionVote::new(room_id, user_id, self.answer)
    }
}
