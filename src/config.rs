use std::env;
use std::sync::Arc;

#[derive(Clone)]
pub struct Config {
    pub mongodb_uri: String,
    pub db_name: String,
    pub jwt_secret: String,
    pub bitcoin_rpc_url: String,
    pub bitcoin_rpc_user: String,
    pub bitcoin_rpc_pass: String,
}

impl Config {
    pub fn from_env() -> Arc<Self> {
        Arc::new(Self {
            mongodb_uri: env::var("MONGODB_URI").expect("MONGODB_URI must be set"),
            db_name: env::var("DB_NAME").unwrap_or_else(|_| "veritas_signum".to_string()),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            bitcoin_rpc_url: env::var("BITCOIN_RPC_URL").expect("BITCOIN_RPC_URL must be set"),
            bitcoin_rpc_user: env::var("BITCOIN_RPC_USER").expect("BITCOIN_RPC_USER must be set"),
            bitcoin_rpc_pass: env::var("BITCOIN_RPC_PASSWORD")
                .expect("BITCOIN_RPC_PASSWORD must be set"),
        })
    }
}
