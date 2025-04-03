pub async fn get_google_credential_location() -> String {
    let credential_path =
        std::env::var("GOOGLE_CREDENTIAL_PATH").expect("set GOOGLE_CREDENTIAL_PATH env variable");

    credential_path
}
