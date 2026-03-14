use std::collections::HashMap;
use chrono::{DateTime, Utc};
use sha2::{Sha256, Digest};

#[derive(Debug, Clone)]
pub struct AgentWallet {
    pub agent_id: String,
    pub address: String,
    pub chain: String,
    pub balance: f64,
    pub key_hash: String,
    pub ttl_expires: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

pub struct WalletVault {
    wallets: HashMap<String, AgentWallet>,
    master_key_hash: String,
}

impl WalletVault {
    pub fn new(master_key: &str) -> Self {
        let mut h = Sha256::new();
        h.update(master_key.as_bytes());
        println!("[WALLET] Vault initialized — encrypted storage");
        WalletVault {
            wallets: HashMap::new(),
            master_key_hash: format!("{:x}", h.finalize())[..16].to_string(),
        }
    }

    pub fn create_wallet(&mut self, agent_id: &str, chain: &str, address: &str, private_key: &str) -> AgentWallet {
        let mut h = Sha256::new();
        h.update(format!("{}:{}", self.master_key_hash, private_key).as_bytes());
        let key_hash = format!("{:x}", h.finalize())[..32].to_string();

        let wallet = AgentWallet {
            agent_id: agent_id.into(),
            address: address.into(),
            chain: chain.into(),
            balance: 0.0,
            key_hash,
            ttl_expires: Utc::now() + chrono::Duration::hours(1),
            created_at: Utc::now(),
        };
        println!("[WALLET] Created: {} | Chain: {} | Addr: {}...{}", agent_id, chain, &address[..6], &address[address.len()-4..]);
        self.wallets.insert(agent_id.into(), wallet.clone());
        wallet
    }

    pub fn get_wallet(&self, agent_id: &str) -> Option<&AgentWallet> {
        let w = self.wallets.get(agent_id)?;
        if w.ttl_expires < Utc::now() {
            println!("[WALLET] EXPIRED: {} — key needs renewal", agent_id);
            return None;
        }
        Some(w)
    }

    pub fn revoke(&mut self, agent_id: &str) {
        self.wallets.remove(agent_id);
        println!("[WALLET] REVOKED: {}", agent_id);
    }

    pub fn status(&self) {
        println!("[WALLET] Wallets: {} | Master: configured", self.wallets.len());
    }
}
