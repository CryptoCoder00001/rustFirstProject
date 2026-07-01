use crate::wallet::Wallet;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: f64,
    pub signature: Option<String>,
}

impl Transaction {
    pub fn new(from: &str, to: &str, amount: f64) -> Self {
        Transaction {
            from: from.to_string(),
            to: to.to_string(),
            amount,
            signature: None,
        }
    }

    /// The canonical data that gets hashed and signed: everything except
    /// the signature field itself (you can't sign a signature).
    pub fn hash(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(format!("{}{}{}", self.from, self.to, self.amount));
        hex::encode(hasher.finalize())
    }

    /// Sign this transaction with the sender's wallet.
    pub fn sign(&mut self, wallet: &Wallet) {
        assert_eq!(
            self.from, wallet.address,
            "you can only sign transactions from your own address"
        );
        self.signature = Some(wallet.sign(&self.hash()));
    }
}
