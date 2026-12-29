use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::domain::{
    file::{ReceivedFileDetails, SentFileDetails},
    user::User,
};

#[derive(Validate, Debug, Default, Clone, Serialize, Deserialize)]
pub struct RegisterUserDto {
    #[validate(length(min = 1, message = "Name is required"))]
    pub name: String,
    #[validate(
        length(min = 1, message = "Email is required"),
        email(message = "Email is invalid")
    )]
    pub email: String,
    #[validate(length(
        min = 6,
        max = 64,
        message = "Password must be between 6 and 64 characters"
    ))]
    pub password: String,
    #[validate(must_match(other = "password", message = "Passwords do not match"))]
    #[serde(rename = "passwordConfirm")]
    pub password_confirm: String,
}

#[derive(Validate, Debug, Default, Clone, Serialize, Deserialize)]
pub struct LoginUserDto {
    #[validate(
        length(min = 1, message = "Email is required"),
        email(message = "Email is invalid")
    )]
    pub email: String,
    #[validate(length(
        min = 6,
        max = 64,
        message = "Password must be between 6 and 64 characters"
    ))]
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct RequestQueryDto {
    #[validate(range(min = 1))]
    pub page: Option<usize>,
    #[validate(range(min = 1, max = 50))]
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FilterUserDto {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub public_key: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl FilterUserDto {
    pub fn filter_user(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.to_owned(),
            email: user.email.to_owned(),
            public_key: user.public_key.to_owned(),
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserData {
    pub user: FilterUserDto,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponseDto {
    pub status: String,
    pub data: UserData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserSendFileDto {
    pub file_id: Uuid,
    pub file_name: String,
    pub recipient_email: String,
    pub expiration_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl UserSendFileDto {
    pub fn filter_send_user_file(file_data: &SentFileDetails) -> Self {
        Self {
            file_id: file_data.file_id,
            file_name: file_data.file_name.to_owned(),
            recipient_email: file_data.recipient_email.to_owned(),
            expiration_date: file_data.expiration_date,
            created_at: file_data.created_at,
        }
    }

    pub fn filter_send_user_files(files: &[SentFileDetails]) -> Vec<Self> {
        files.iter().map(Self::filter_send_user_file).collect()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserSendFileListResponseDto {
    pub status: String,
    pub files: Vec<UserSendFileDto>,
    pub results: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserReceiveFileDto {
    #[serde(rename = "file_id")]
    pub shared_link_id: Uuid,
    pub file_name: String,
    pub sender_email: String,
    pub expiration_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl UserReceiveFileDto {
    pub fn filter_receive_user_file(file_data: &ReceivedFileDetails) -> Self {
        Self {
            shared_link_id: file_data.shared_link_id,
            file_name: file_data.file_name.to_owned(),
            sender_email: file_data.sender_email.to_owned(),
            expiration_date: file_data.expiration_date,
            created_at: file_data.created_at,
        }
    }

    pub fn filter_receive_user_files(files: &[ReceivedFileDetails]) -> Vec<Self> {
        files.iter().map(Self::filter_receive_user_file).collect()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserReceiveFileListResponseDto {
    pub status: String,
    pub files: Vec<UserReceiveFileDto>,
    pub results: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserLoginResponseDto {
    pub status: String,
    pub token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Response {
    pub status: &'static str,
    pub message: String,
}

#[derive(Validate, Debug, Default, Clone, Serialize, Deserialize)]
pub struct NameUpdateDto {
    #[validate(length(min = 1, message = "Name is required"))]
    pub name: String,
}

#[derive(Debug, Validate, Default, Clone, Serialize, Deserialize)]
pub struct UserPasswordUpdateDto {
    #[validate(length(
        min = 6,
        max = 64,
        message = "New password must be between 6 and 64 characters"
    ))]
    pub new_password: String,
    #[validate(must_match(other = "new_password", message = "New passwords do not match"))]
    pub new_password_confirm: String,
    #[validate(length(
        min = 6,
        max = 64,
        message = "Old password must be between 6 and 64 characters"
    ))]
    pub old_password: String,
}

#[derive(Validate, Debug, Default, Clone, Serialize, Deserialize)]
pub struct SearchQueryByEmailDTO {
    #[validate(length(min = 1, message = "Query is required"))]
    pub query: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FilterEmailDto {
    pub email: String,
}

impl FilterEmailDto {
    pub fn filter_email(user: &User) -> Self {
        Self {
            email: user.email.to_owned(),
        }
    }

    pub fn filter_emails(users: &[User]) -> Vec<Self> {
        users.iter().map(Self::filter_email).collect()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailListResponseDto {
    pub status: String,
    pub emails: Vec<FilterEmailDto>,
}

#[derive(Validate, Debug, Default, Clone, Serialize, Deserialize)]
pub struct FileUploadDtos {
    #[validate(email(message = "Invalid email format"))]
    pub recipient_email: String,
    #[validate(length(
        min = 6,
        max = 64,
        message = "Password must be between 6 and 64 characters"
    ))]
    pub password: String,
    #[validate(custom(function = "validate_expiration_date"))]
    pub expiration_date: String,
}

fn validate_expiration_date(expiration_date: &str) -> Result<(), ValidationError> {
    if expiration_date.is_empty() {
        let mut error = ValidationError::new("expiration_date_required");
        error.message = Some(Cow::Borrowed("Expiration date is required."));
        return Err(error);
    }

    let parsed_date = DateTime::parse_from_rfc3339(expiration_date).map_err(|_| {
        let mut error = ValidationError::new("invalid_date_format");
        error.message = Some(Cow::Borrowed(
            "Invalid date format. Expected RFC3339 timestamp.",
        ));
        error
    })?;

    if parsed_date <= Utc::now() {
        let mut error = ValidationError::new("expiration_date_future");
        error.message = Some(Cow::Borrowed("Expiration date must be in the future."));
        return Err(error);
    }

    Ok(())
}

#[derive(Validate, Debug, Clone, Serialize, Deserialize)]
pub struct RetrieveFileDto {
    pub shared_id: Uuid,
    #[validate(length(
        min = 6,
        max = 64,
        message = "Password must be between 6 and 64 characters"
    ))]
    pub password: String,
}
