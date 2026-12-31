use crate::dto::common::PublicUser;
use crate::dto::{validate_max_len, Validate};
use crate::error::{ApiError, ApiResult};
use crate::models::UserSettings;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub display_name: String,
    pub device_id: Option<String>,
}

impl Validate for RegisterRequest {
    fn validate(&self) -> ApiResult<()> {
        if self.password.len() < 8 {
            return Err(ApiError::bad_request("La password deve avere almeno 8 caratteri"));
        }
        validate_max_len("email", &self.email, 254)?;
        validate_max_len("password", &self.password, 200)?;
        validate_max_len("display_name", &self.display_name, 200)?;
        if let Some(dev) = &self.device_id {
            validate_max_len("device_id", dev, 100)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    pub device_id: Option<String>,
}

impl Validate for LoginRequest {
    fn validate(&self) -> ApiResult<()> {
        if self.email.trim().is_empty() || self.password.is_empty() {
            return Err(ApiError::bad_request("Email e password sono obbligatorie"));
        }
        validate_max_len("email", &self.email, 254)?;
        validate_max_len("password", &self.password, 200)?;
        if let Some(dev) = &self.device_id {
            validate_max_len("device_id", dev, 100)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct GuestRequest {
    #[serde(default)]
    pub display_name: String,
    pub device_id: Option<String>,
}

impl Validate for GuestRequest {
    fn validate(&self) -> ApiResult<()> {
        validate_max_len("display_name", &self.display_name, 200)?;
        if let Some(dev) = &self.device_id {
            validate_max_len("device_id", dev, 100)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AuthResponse {
    pub token: String,
    pub user: PublicUser,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MeResponse {
    pub user: PublicUser,
    pub settings: UserSettings,
}
