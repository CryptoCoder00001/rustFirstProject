use crate::transaction::Transaction;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: i64,
    pub transactions: Vec<Transaction>,
    pub prev_hash: String,
    pub hash: String,
    pub nonce: u64,
}

impl Block {
    pub fn new(index: u64, transactions: Vec<Transaction>, prev_hash: String) -> Self {
        let mut block = Block {
            index,
            timestamp: Utc::now().timestamp(),
            transactions,
            prev_hash,
            hash: String::new(),
            nonce: 0,
        };
        block.hash = block.calculate_hash();
        block
    }

    pub fn calculate_hash(&self) -> String {
        let payload = format!(
            "{}{}{}{}{}",
            self.index,
            self.timestamp,
            serde_json::to_string(&self.transactions).expect("transactions always serialize"),
            self.prev_hash,
            self.nonce
        );
        let mut hasher = Sha256::new();
        hasher.update(payload);
        hex::encode(hasher.finalize())
    }

    /// Proof-of-work: keep bumping the nonce until the hash starts with
    /// `difficulty` leading zero hex characters. This is the same basic
    /// idea Bitcoin mining uses, just at a much smaller scale.
    pub fn mine(&mut self, difficulty: usize) {
        let target = "0".repeat(difficulty);
        while self.hash[..difficulty] != target {
            self.nonce += 1;
            self.hash = self.calculate_hash();
        }
    }
}

impl fmt::Display for Block {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Block #{}", self.index)?;
        writeln!(f, "  prev_hash : {}", self.prev_hash)?;
        writeln!(f, "  hash      : {}", self.hash)?;
        writeln!(f, "  nonce     : {}", self.nonce)?;
        writeln!(f, "  txs       : {}", self.transactions.len())
    }
}
