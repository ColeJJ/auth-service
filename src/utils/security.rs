use crate::models::auth::{Token};
use crate::utils::responses::Error;
use sha2::digest::Output;
use sha2::{Digest, Sha256};
use std::time::SystemTime;

pub fn hash_pw(password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(password);
    let hash: Output<Sha256> = hasher.finalize();

    hex::encode(hash)
}

pub fn generate_access_token(username: &String, jwt_secret: &String) -> Result<String, Error> {
    let exp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 900;

    let claim = Token {
        sub: username.clone(),
        exp,
    };

    let access_token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claim,
        &jsonwebtoken::EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|_| Error::JWTCreationError())?;

    Ok(access_token)
}

pub fn generate_refresh_token() -> String {
    let charset = "12345678";
    random_string::generate(10, charset)
}
