use crate::application::dtos::proof::ProofResponse;
use crate::domain::entities::proof::{Proof, ProofStatus};
use crate::domain::error::DomainError;
use crate::domain::repositories::proof_repository::ProofRepository;
use crate::domain::types::{ProofHash, UserId};
use chrono::Utc;
use mongodb::bson::oid::ObjectId;
use std::sync::Arc;

pub struct ProofUseCases {
    proof_repository: Arc<dyn ProofRepository>,
}

impl ProofUseCases {
    pub fn new(proof_repository: Arc<dyn ProofRepository>) -> Self {
        Self { proof_repository }
    }

    pub async fn create_proof(
        &self,
        user_id: &str,
        file_name: String,
        hash: String,
    ) -> Result<(), DomainError> {
        let mut hash_bytes = [0u8; 32];
        hex::decode_to_slice(&hash, &mut hash_bytes)
            .map_err(|_| DomainError::ValidationError("Invalid hash format".to_string()))?;
        let proof_hash = ProofHash::new(hash_bytes);

        if let Some(_) = self.proof_repository.find_by_hash(&proof_hash).await? {
            return Ok(());
        }

        let user_oid = ObjectId::parse_str(user_id)
            .map_err(|_| DomainError::ValidationError("Invalid User ID".to_string()))?;

        let new_proof = Proof {
            id: None,
            user_id: UserId::new(user_oid),
            file_name,
            hash: proof_hash,
            status: ProofStatus::Pending,
            transaction_id: None,
            merkle_path: None,
            block_number: None,
            created_at: Utc::now(),
            confirmed_at: None,
        };

        self.proof_repository.create(new_proof).await?;

        Ok(())
    }

    pub async fn list_proofs(
        &self,
        user_id: &str,
        page: Option<u64>,
        limit: Option<u64>,
    ) -> Result<Vec<ProofResponse>, DomainError> {
        let limit = limit.unwrap_or(10);
        let offset = page.unwrap_or(1).saturating_sub(1) * limit;

        let proofs = self
            .proof_repository
            .find_by_user_id(user_id, Some(limit), Some(offset))
            .await?;
        Ok(proofs.into_iter().map(ProofResponse::from).collect())
    }

    pub async fn get_proof(&self, id: &str) -> Result<ProofResponse, DomainError> {
        let proof = self
            .proof_repository
            .find_by_id(id)
            .await?
            .ok_or(DomainError::NotFound)?;
        Ok(ProofResponse::from(proof))
    }

    pub async fn verify_proof(&self, hash: &str) -> Result<ProofResponse, DomainError> {
        let mut hash_bytes = [0u8; 32];
        hex::decode_to_slice(hash, &mut hash_bytes)
            .map_err(|_| DomainError::ValidationError("Invalid hash format".to_string()))?;
        let proof_hash = ProofHash::new(hash_bytes);

        let proof = self
            .proof_repository
            .find_by_hash(&proof_hash)
            .await?
            .ok_or(DomainError::NotFound)?;
        Ok(ProofResponse::from(proof))
    }
}
