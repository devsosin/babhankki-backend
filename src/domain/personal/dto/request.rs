use serde::{Deserialize, Serialize};

use crate::domain::personal::entity::{PersonalAnswer, PersonalitiesTest};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewPersonalTest {
    answers: Vec<NewPersonalAnswer>,
}

impl NewPersonalTest {
    pub fn to_test_entity(&self, user_id: i64) -> PersonalitiesTest {
        PersonalitiesTest::new(user_id)
    }

    pub fn to_answer_entities(&self) -> Vec<PersonalAnswer> {
        self.answers.iter().map(|r| r.to_entity()).collect()
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewPersonalAnswer {
    question_id: i32,
    answer: i32,
}

impl NewPersonalAnswer {
    pub fn to_entity(&self) -> PersonalAnswer {
        PersonalAnswer::new(self.question_id, self.answer)
    }
}
