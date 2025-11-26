use crate::application::dtos::auth::{LoginRequest, LoginResponse, RegisterRequest, TokenResponse};
use crate::domain::entities::user::User;
use crate::domain::error::DomainError;
use crate::domain::repositories::user_repository::UserRepository;
use crate::infrastructure::hashing::HashingService;
use crate::infrastructure::jwt::JwtService;
use chrono::Utc;
use std::sync::Arc;

pub struct AuthUseCases {
    user_repository: Arc<dyn UserRepository>,
    jwt_service: JwtService,
}

impl AuthUseCases {
    pub fn new(user_repository: Arc<dyn UserRepository>, jwt_service: JwtService) -> Self {
        Self {
            user_repository,
            jwt_service,
        }
    }

    pub async fn register(&self, req: RegisterRequest) -> Result<LoginResponse, DomainError> {
        if self
            .user_repository
            .find_by_email(&req.email)
            .await?
            .is_some()
        {
            return Err(DomainError::AlreadyExists);
        }

        let password_hash = HashingService::hash_password(&req.password)?;

        let new_user = User {
            id: None,
            name: req.name,
            email: req.email,
            password_hash,
            created_at: Utc::now(),
        };

        let created_user = self.user_repository.create(&new_user).await?;
        let user_id = created_user.id.unwrap().to_hex();

        let (access_token, expires_in) = self.jwt_service.sign(&user_id)?;

        Ok(LoginResponse {
            token: TokenResponse {
                access_token,
                expires_in,
            },
            user: created_user.into(),
        })
    }

    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse, DomainError> {
        let user = self
            .user_repository
            .find_by_email(&req.email)
            .await?
            .ok_or(DomainError::Unauthorized)?;

        if !HashingService::verify_password(&req.password, &user.password_hash)? {
            return Err(DomainError::Unauthorized);
        }

        let user_id = user.id.unwrap().to_hex();
        let (access_token, expires_in) = self.jwt_service.sign(&user_id)?;

        Ok(LoginResponse {
            token: TokenResponse {
                access_token,
                expires_in,
            },
            user: user.into(),
        })
    }
}
