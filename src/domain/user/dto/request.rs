use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct EditPassword {
    new: String,
    original: String, // password confirm
}

impl EditPassword {
    pub fn new(new: String, original: String) -> Self {
        Self { new, original }
    }

    pub fn get_password(&self) -> &str {
        &self.original
    }

    pub fn get_new_password(&self) -> &str {
        &self.new
    }
}
