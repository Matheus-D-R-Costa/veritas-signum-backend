use crate::application::use_cases::proof::ProofUseCases;
use crate::domain::error::DomainError;
use crate::infrastructure::jwt::Claims;
use crate::interface::state::AppState;
use axum::{
    Extension, Json,
    extract::{Multipart, Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use futures::stream::StreamExt;
use sha2::{Digest, Sha256};

pub async fn upload_proof(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, DomainError> {
    let mut file_name = String::from("unknown");
    let mut hasher = Sha256::new();
    let mut file_found = false;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| DomainError::ValidationError("Multipart error".into()))?
    {
        let name = field.name().unwrap_or("").to_string();

        if name == "fileName" {
            if let Ok(txt) = field.text().await {
                file_name = txt;
            }
        } else if name == "file" {
            file_found = true;
            let mut stream = field;
            while let Some(chunk) = stream.next().await {
                let bytes = chunk
                    .map_err(|e| DomainError::ValidationError(format!("Upload error: {}", e)))?;
                hasher.update(&bytes);
            }
        }
    }

    if !file_found {
        return Err(DomainError::ValidationError("File field is missing".into()));
    }

    let hash = format!("{:x}", hasher.finalize());

    ProofUseCases::new(state.proof_repo)
        .create_proof(&claims.sub, file_name, hash)
        .await?;

    Ok(StatusCode::CREATED)
}

#[derive(serde::Deserialize)]
pub struct PaginationQuery {
    pub page: Option<u64>,
    pub limit: Option<u64>,
}

pub async fn list_proofs(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    axum::extract::Query(query): axum::extract::Query<PaginationQuery>,
) -> Result<impl IntoResponse, DomainError> {
    let use_case = ProofUseCases::new(state.proof_repo.clone());

    let res = use_case
        .list_proofs(&claims.sub, query.page, query.limit)
        .await?;
    Ok((StatusCode::OK, Json(res)))
}

pub async fn get_proof(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DomainError> {
    let use_case = ProofUseCases::new(state.proof_repo.clone());

    let res = use_case.get_proof(&id).await?;
    Ok((StatusCode::OK, Json(res)))
}

pub async fn verify_proof(
    State(state): State<AppState>,
    Path(hash): Path<String>,
) -> Result<impl IntoResponse, DomainError> {
    let use_case = ProofUseCases::new(state.proof_repo.clone());

    let res = use_case.verify_proof(&hash).await?;
    Ok((StatusCode::OK, Json(res)))
}
