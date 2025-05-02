use regex::Regex;
use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewImage {
    #[validate(length(min = 5), custom(function = "validation_image"))]
    file_name: String,
}

impl NewImage {
    pub fn get_file_name(&self) -> &str {
        &self.file_name
    }
}

fn validation_image(file_name: &str) -> Result<(), ValidationError> {
    let image_regex = Regex::new(r#"^.*\.(jpg|jpeg|png|webp|avif|svg)$"#).unwrap();
    if !image_regex.is_match(file_name) {
        return Err(ValidationError::new("invalid_image"));
    }

    Ok(())
}
