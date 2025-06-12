use crate::utils::security::hash_pw;

pub fn validate_pw(plain_input_pw: &str, saved_pw: &str) -> bool {
    let hashed_input_pw = hash_pw(plain_input_pw);
    hashed_input_pw == saved_pw
}
