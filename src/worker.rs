use crate::config::Config;
use crate::domain::entities::proof::{MerkleNode, ProofStatus};
use crate::domain::repositories::proof_repository::ProofRepository;
use crate::infrastructure::bitcoin::BitcoinService;
use rs_merkle::{MerkleTree, algorithms::Sha256};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::time::sleep;
use tracing::{error, info};

pub struct Worker {
    proof_repo: Arc<dyn ProofRepository>,
    bitcoin_service: BitcoinService,
}

impl Worker {
    pub fn new(proof_repo: Arc<dyn ProofRepository>, config: Arc<Config>) -> Self {
        Self {
            proof_repo,
            bitcoin_service: BitcoinService::new(&config),
        }
    }

    pub async fn run(self, mut shutdown: broadcast::Receiver<()>) {
        info!("Veritas Worker: Started (Waiting for proofs...)");

        loop {
            tokio::select! {
                _ = shutdown.recv() => {
                    info!("Worker received shutdown signal. Exiting loop.");
                    break;
                }
                _ = sleep(Duration::from_secs(60)) => {
                    if let Err(e) = self.process_batch().await {
                        error!("Error in anchoring cycle: {:?}", e);
                    }
                }
            }
        }
        info!("Veritas Worker: Shutdown.");
    }

    async fn process_batch(&self) -> Result<(), String> {
        let pending_proofs = self
            .proof_repo
            .find_pending()
            .await
            .map_err(|e| e.to_string())?;

        if pending_proofs.is_empty() {
            return Ok(());
        }

        info!("Found {} pending proofs", pending_proofs.len());

        let leaves: Vec<[u8; 32]> = pending_proofs
            .iter()
            .map(|p| {
                let mut hash = [0u8; 32];
                hex::decode_to_slice(&p.hash, &mut hash).expect("Invalid hash in DB");
                hash
            })
            .collect();

        let merkle_tree = MerkleTree::<Sha256>::from_leaves(&leaves);
        let root_hex = merkle_tree.root_hex().ok_or("Failed to generate root")?;

        info!("Anchoring Merkle Root: {}", root_hex);

        let txid = match self.bitcoin_service.send_op_return(&root_hex) {
            Ok(id) => id,
            Err(e) => {
                error!("Failed to send OP_RETURN tx: {}", e);
                return Err(e);
            }
        };

        info!("Anchored in TX: {}", txid);

        for (i, mut proof) in pending_proofs.into_iter().enumerate() {
            proof.transaction_id = Some(txid.clone());
            proof.status = ProofStatus::Confirmed;
            proof.confirmed_at = Some(chrono::Utc::now());

            let proof_indices = vec![i];
            let merkle_proof = merkle_tree.proof(&proof_indices);
            let proof_hashes = merkle_proof.proof_hashes();

            let mut current_index = i;
            let mut path = Vec::new();

            for hash_bytes in proof_hashes {
                let direction = if current_index % 2 == 0 {
                    "Right"
                } else {
                    "Left"
                };
                path.push(MerkleNode {
                    direction: direction.to_string(),
                    hash: hex::encode(hash_bytes),
                });
                current_index /= 2;
            }

            proof.merkle_path = Some(path);

            if let Err(e) = self.proof_repo.update(&proof).await {
                error!("Failed to update proof {}: {:?}", proof.hash, e);
            }
        }

        Ok(())
    }
}
