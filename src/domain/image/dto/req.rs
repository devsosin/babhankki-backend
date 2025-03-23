use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewImage {
    file_name: String,
}

impl NewImage {
    pub fn new(file_name: String) -> Self {
        Self { file_name }
    }

    pub fn len(&self) -> usize {
        self.file_name.len()
    }

    pub fn get_file_name(&self) -> &str {
        &self.file_name
    }
}
