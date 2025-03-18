
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct EditUser {
    profile_id: Option<i32>,
    password: Option<EditPassword>,
    phone: Option<String>,
    nickname: Option<String>,
}

impl EditUser {
    pub fn new(
        profile_id: Option<i32>,
        password: Option<EditPassword>,
        phone: Option<String>,
        nickname: Option<String>,
    ) -> Self {
        Self {
            profile_id,
            password,
            phone,
            nickname,
        }
    }
    pub fn get_password(&self) -> &Option<EditPassword> {
        &self.password
    }
    pub fn get_phone(&self) -> &Option<String> {
        &self.phone
    }

    pub fn to_update(self) -> UpdateUser {
        let profile_id = match self.profile_id {
            // 프로필 내리기 -> 0이면
            Some(v) if v == 0 => FieldUpdate::SetNone,
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let password: FieldUpdate<String> = match self.password {
            Some(v) => FieldUpdate::Set(v.new),
            None => FieldUpdate::NoChange,
        };
        let phone = match self.phone {
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        let nickname = match self.nickname {
            Some(v) => FieldUpdate::Set(v),
            None => FieldUpdate::NoChange,
        };
        UpdateUser::new(profile_id, password, phone, nickname)
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct LoginInfo {
    username: String,
    password: String,
    login_type: LoginType,
    email: Option<String>,
    nickname: Option<String>,
    access_token: Option<String>,
}

impl LoginInfo {
    pub fn new(
        username: String,
        password: String,
        login_type: LoginType,
        email: Option<String>,
        nickname: Option<String>,
        access_token: Option<String>,
    ) -> Self {
        Self {
            username,
            password,
            login_type,
            email,
            nickname,
            access_token,
        }
    }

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

    pub fn get_nickname(&self) -> &Option<String> {
        &self.nickname
    }

    pub fn get_access_token(&self) -> &Option<String> {
        &self.access_token
    }

    pub fn to_entity(&self) -> User {
        User::new(
            self.username.to_string(),
            self.password.to_string(),
            self.nickname.as_ref().unwrap().to_string(),
            self.email.as_ref().unwrap().to_string(),
            self.login_type.to_string(),
        )
    }
}