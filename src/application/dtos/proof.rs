use crate::domain::entities::proof::{MerkleNode, Proof, ProofStatus};
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Debug, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProofResponse {
    pub id: String,
    pub user_id: String,
    pub file_name: String,
    pub hash: String,
    pub status: ProofStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merkle_path: Option<Vec<MerkleNode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_number: Option<u64>,
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed_at: Option<DateTime<Utc>>,
}

impl From<Proof> for ProofResponse {
    fn from(proof: Proof) -> Self {
        Self {
            id: proof.id.map(|oid| oid.to_hex()).unwrap_or_default(),
            user_id: proof.user_id.to_hex(),
            file_name: proof.file_name,
            hash: hex::encode(proof.hash),
            status: proof.status,
            transaction_id: proof.transaction_id,
            merkle_path: proof.merkle_path,
            block_number: proof.block_number,
            created_at: proof.created_at,
            confirmed_at: proof.confirmed_at,
        }
    }
}
