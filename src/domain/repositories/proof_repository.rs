use crate::domain::entities::proof::Proof;
use crate::domain::error::DomainError;
use crate::domain::types::ProofHash;
use async_trait::async_trait;

#[async_trait]
pub trait ProofRepository: Send + Sync {
    async fn create(&self, proof: Proof) -> Result<Proof, DomainError>;
    async fn find_by_id(&self, id: &str) -> Result<Option<Proof>, DomainError>;
    async fn find_by_hash(&self, hash: &ProofHash) -> Result<Option<Proof>, DomainError>;
    async fn find_by_user_id(
        &self,
        user_id: &str,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<Proof>, DomainError>;
    async fn find_pending(&self) -> Result<Vec<Proof>, DomainError>;
    async fn update(&self, proof: &Proof) -> Result<Proof, DomainError>;
}
