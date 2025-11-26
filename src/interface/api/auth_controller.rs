use crate::application::dtos::auth::{LoginRequest, RegisterRequest};
use crate::application::use_cases::auth::AuthUseCases;
use crate::domain::error::DomainError;
use crate::interface::state::AppState;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use crate::infrastructure::jwt::JwtService;

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<impl IntoResponse, DomainError> {
    let jwt_service = JwtService::new(state.config.jwt_secret.clone());
    let use_case = AuthUseCases::new(state.user_repo.clone(), jwt_service);

    let res = use_case.register(req).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<impl IntoResponse, DomainError> {
    let jwt_service = JwtService::new(state.config.jwt_secret.clone());
    let use_case = AuthUseCases::new(state.user_repo.clone(), jwt_service);

    let res = use_case.login(req).await?;
    Ok((StatusCode::OK, Json(res)))
}
