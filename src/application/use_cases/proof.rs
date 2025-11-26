use crate::application::dtos::proof::ProofResponse;
use crate::domain::entities::proof::{Proof, ProofStatus};
use crate::domain::error::DomainError;
use crate::domain::repositories::proof_repository::ProofRepository;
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
        if let Some(_) = self.proof_repository.find_by_hash(&hash).await? {
            return Ok(());
        }

        let user_oid = ObjectId::parse_str(user_id)
            .map_err(|_| DomainError::ValidationError("Invalid User ID".to_string()))?;

        let new_proof = Proof {
            id: None,
            user_id: user_oid,
            file_name,
            hash: hash.clone(),
            status: ProofStatus::Pending,
            transaction_id: None,
            merkle_path: None,
            block_number: None,
            created_at: Utc::now(),
            confirmed_at: None,
        };

        self.proof_repository.create(&new_proof).await?;

        Ok(())
    }

    pub async fn list_proofs(&self, user_id: &str) -> Result<Vec<ProofResponse>, DomainError> {
        let proofs = self.proof_repository.find_by_user_id(user_id).await?;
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
        let proof = self
            .proof_repository
            .find_by_hash(hash)
            .await?
            .ok_or(DomainError::NotFound)?;
        Ok(ProofResponse::from(proof))
    }
}
