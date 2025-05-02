use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct NewUserInterests {
    #[validate(custom(function = "validation_ids"))]
    interest_ids: Vec<i32>,
}

impl NewUserInterests {
    pub fn get_interest_ids(&self) -> &Vec<i32> {
        &self.interest_ids
    }
}

fn validation_ids(interest_ids: &Vec<i32>) -> Result<(), ValidationError> {
    for id in interest_ids {
        if *id < 1 {
            return Err(ValidationError::new("invalid_id"));
        }
    }

    Ok(())
}
