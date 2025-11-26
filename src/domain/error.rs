use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Entity not found")]
    NotFound,
    #[error("Database error: {0}")]
    DatabaseError(String),
    #[error("Validation error: {0}")]
    ValidationError(String),
    #[error("Entity already exists")]
    AlreadyExists,
    #[error("Unauthorized access")]
    Unauthorized,
}

impl IntoResponse for DomainError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            DomainError::NotFound => (StatusCode::NOT_FOUND, "Resource not found"),
            DomainError::ValidationError(_) => (StatusCode::BAD_REQUEST, "Validation error"),
            DomainError::AlreadyExists => (StatusCode::CONFLICT, "Resource already exists"),
            DomainError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized"),
            DomainError::DatabaseError(_) => {
                tracing::error!("Database Error: {:?}", self);
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
            }
        };

        let body = Json(json!({
            "error": error_message,
            "details": self.to_string()
        }));

        (status, body).into_response()
    }
}
