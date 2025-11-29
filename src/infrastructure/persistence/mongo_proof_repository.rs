use crate::domain::entities::proof::Proof;
use crate::domain::error::DomainError;
use crate::domain::repositories::proof_repository::ProofRepository;
use crate::domain::types::ProofHash;
use async_trait::async_trait;
use futures::stream::TryStreamExt;
use mongodb::{Collection, Database, bson::doc};

pub struct MongoProofRepository {
    collection: Collection<Proof>,
}

impl MongoProofRepository {
    pub fn new(db: &Database) -> Self {
        Self {
            collection: db.collection("proofs"),
        }
    }
}

#[async_trait]
impl ProofRepository for MongoProofRepository {
    async fn create(&self, mut proof: Proof) -> Result<Proof, DomainError> {
        if self.find_by_hash(&proof.hash).await?.is_some() {
            return Err(DomainError::AlreadyExists);
        }

        let result = self
            .collection
            .insert_one(&proof, None)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        proof.id =
            Some(result.inserted_id.as_object_id().ok_or_else(|| {
                DomainError::DatabaseError("Failed to get inserted ID".to_string())
            })?);

        Ok(proof)
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<Proof>, DomainError> {
        let oid = mongodb::bson::oid::ObjectId::parse_str(id)
            .map_err(|_| DomainError::ValidationError("Invalid ID format".to_string()))?;

        self.collection
            .find_one(doc! { "_id": oid }, None)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))
    }

    async fn find_by_hash(&self, hash: &ProofHash) -> Result<Option<Proof>, DomainError> {
        self.collection
            .find_one(doc! { "hash": mongodb::bson::Binary { subtype: mongodb::bson::spec::BinarySubtype::Generic, bytes: hash.0.to_vec() } }, None)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))
    }

    async fn find_by_user_id(
        &self,
        user_id: &str,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<Proof>, DomainError> {
        let oid = mongodb::bson::oid::ObjectId::parse_str(user_id)
            .map_err(|_| DomainError::ValidationError("Invalid User ID format".to_string()))?;

        let find_options = mongodb::options::FindOptions::builder()
            .limit(limit.map(|l| l as i64))
            .skip(offset.map(|o| o as u64))
            .sort(doc! { "created_at": -1 })
            .build();

        let mut cursor = self
            .collection
            .find(doc! { "user_id": oid }, find_options)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        let mut proofs = Vec::new();
        while let Some(proof) = cursor
            .try_next()
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?
        {
            proofs.push(proof);
        }

        Ok(proofs)
    }

    async fn find_pending(&self) -> Result<Vec<Proof>, DomainError> {
        let mut cursor = self
            .collection
            .find(doc! { "status": "PENDING" }, None)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        let mut proofs = Vec::new();
        while let Some(proof) = cursor
            .try_next()
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?
        {
            proofs.push(proof);
        }

        Ok(proofs)
    }

    async fn update(&self, proof: &Proof) -> Result<Proof, DomainError> {
        let oid = proof.id.ok_or(DomainError::ValidationError(
            "Proof ID is missing".to_string(),
        ))?;

        self.collection
            .replace_one(doc! { "_id": oid }, proof, None)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(proof.clone())
    }
}
