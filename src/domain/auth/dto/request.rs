use chrono::NaiveDate;
use regex::Regex;
use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

use crate::domain::{auth::constants::login::LoginType, user::entity::User};

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone, Validate)]
pub struct LoginInfo {
    #[validate(length(min = 4))]
    username: String,
    #[validate(length(min = 8))]
    password: String,
    login_type: LoginType,

    #[validate(email)]
    email: Option<String>,

    #[validate(custom(function = "validation_phone"))]
    phone: Option<String>,
    #[validate(length(min = 2))]
    name: Option<String>,
    birth: Option<NaiveDate>,
    gender: Option<bool>,
    access_token: Option<String>,
}

fn validation_phone(phone: &str) -> Result<(), ValidationError> {
    let phone_regex = Regex::new(r#"^[\d\s\-\(\)]+$"#).unwrap();
    let sanitized_input: String = phone.chars().filter(|c| c.is_digit(10)).collect();
    if !phone_regex.is_match(phone) && sanitized_input.len() < 10 {
        return Err(ValidationError::new("invalid_phone"));
    }

    Ok(())
}

impl LoginInfo {
    pub fn get_login_type(&self) -> &LoginType {
        &self.login_type
    }

    pub fn get_username(&self) -> &str {
        &self.username
    }

    pub fn get_password(&self) -> &str {
        &self.password
    }

    pub fn get_email(&self) -> &Option<String> {
        &self.email
    }

    pub fn get_access_token(&self) -> &Option<String> {
        &self.access_token
    }

    pub fn to_entity(&self, hashed_password: String) -> User {
        User::new(
            self.username.to_string(),
            hashed_password,
            self.email.as_ref().unwrap().to_string(),
            self.phone.clone(),
            self.name.clone(),
            self.birth,
            self.gender,
            self.login_type.to_string(),
        )
    }
}
