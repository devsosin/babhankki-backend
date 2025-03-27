use serde::{Deserialize, Serialize};

use jsonwebtoken::{
    DecodingKey, EncodingKey, Header, Validation, decode, encode, errors::Result as JWT_Result,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: i64,
    pub iat: usize,
    pub exp: usize,
    pub username: Option<String>,
    pub is_admin: bool,
}

pub fn create_jwt(
    user_id: i64,
    username: Option<String>,
    is_admin: bool,
    jwt_secret: &str,
    exp_time: i64,
) -> JWT_Result<String> {
    let now = chrono::Utc::now();
    let iat = now.timestamp() as usize;
    let exp = (now + chrono::Duration::minutes(exp_time)).timestamp() as usize;
    let claims: TokenClaims = TokenClaims {
        sub: user_id,
        iat,
        exp,
        username,
        is_admin,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_ref()),
    )
}

pub fn decode_jwt(token: &str, jwt_secret: &str) -> JWT_Result<TokenClaims> {
    decode::<TokenClaims>(
        &token,
        &DecodingKey::from_secret(jwt_secret.as_ref()),
        &Validation::default(),
    )
    .map(|d| d.claims)
}
