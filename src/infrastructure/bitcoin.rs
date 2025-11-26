use bitcoincore_rpc::{Auth, Client, RpcApi};
use serde_json::json;
use crate::config::Config;

pub struct BitcoinService {
    client: Client,
}

impl BitcoinService {
    pub fn new(config: &Config) -> Self {
        let url = &config.bitcoin_rpc_url;
        let user = &config.bitcoin_rpc_user;
        let pass = &config.bitcoin_rpc_pass;

        let client = Client::new(url, Auth::UserPass(user.clone(), pass.clone()))
            .expect("Failed to create Bitcoin RPC client");
        Self { client }
    }

pub fn send_op_return(&self, data_hex: &str) -> Result<String, String> {
        let inputs = json!([]);
        let outputs = json!([{ "data": data_hex }]);

        let tx_hex: String = self.client
            .call("createrawtransaction", &[inputs, outputs])
            .map_err(|e| format!("Create raw tx failed: {}", e))?;

        let funded = self
            .client
            .fund_raw_transaction(tx_hex.clone(), None, None)
            .map_err(|e| format!("Fund raw tx failed: {}", e))?;

        let signed = self
            .client
            .sign_raw_transaction_with_wallet(&funded.hex, None, None)
            .map_err(|e| format!("Sign raw tx failed: {}", e))?;

        if !signed.complete {
            return Err("Failed to sign transaction completely".to_string());
        }

        let txid = self
            .client
            .send_raw_transaction(&signed.hex)
            .map_err(|e| format!("Send raw tx failed: {}", e))?;

        Ok(txid.to_string())
    }
}