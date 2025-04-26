use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct QuestionResponse {
    questions: Vec<ContentInfo>,
}

impl QuestionResponse {
    pub fn new(questions: Vec<ContentInfo>) -> Self {
        Self { questions }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct ContentInfo {
    id: i32,
    question: String,
}

impl ContentInfo {
    pub fn new(id: i32, question: String) -> Self {
        Self { id, question }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct QuestionVoteResponse {
    answers: Vec<i32>,
}

impl QuestionVoteResponse {
    pub fn new(answers: Vec<i32>) -> Self {
        Self { answers }
    }
}
