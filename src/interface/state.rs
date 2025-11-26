use crate::config::Config;
use crate::domain::repositories::{
    proof_repository::ProofRepository, user_repository::UserRepository,
};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub user_repo: Arc<dyn UserRepository>,
    pub proof_repo: Arc<dyn ProofRepository>,
    pub config: Arc<Config>,
}
