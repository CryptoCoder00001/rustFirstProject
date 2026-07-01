use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// A wallet holds a private key and exposes a public-facing `address`.
///
/// NOTE on realism: real Web3 wallets (MetaMask, a Bitcoin wallet, etc.) use
/// *asymmetric* cryptography — ECDSA on secp256k1, or EdDSA on ed25519. That
/// lets anyone verify a signature using only your PUBLIC key, without ever
/// touching your private key. This toy project uses HMAC (a *symmetric*
/// primitive) instead, so `verify()` here cheats by using the private key
/// directly. It's enough to learn signing/hashing mechanics in Rust without
/// pulling in a heavy elliptic-curve crate. See README.md for how to upgrade
/// this to real asymmetric signatures (e.g. with `ed25519-dalek` or `k256`).
#[derive(Debug, Clone)]
pub struct Wallet {
    pub address: String,
    private_key: [u8; 32],
}

impl Wallet {
    /// Generate a brand new wallet with a random 256-bit private key.
    pub fn new() -> Self {
        let mut private_key = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut private_key);
        let address = Self::derive_address(&private_key);
        Wallet {
            address,
            private_key,
        }
    }

    /// Derive a public "address" from the private key, Ethereum-style:
    /// hash the key and take the first 20 bytes.
    fn derive_address(private_key: &[u8; 32]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(private_key);
        let full = hasher.finalize();
        format!("0x{}", hex::encode(&full[..20]))
    }

    /// Sign arbitrary data (here: a transaction hash) with this wallet's key.
    pub fn sign(&self, data: &str) -> String {
        let mut mac =
            HmacSha256::new_from_slice(&self.private_key).expect("HMAC accepts any key length");
        mac.update(data.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }

    /// Check that `signature` really was produced by this wallet's key over `data`.
    pub fn verify(&self, data: &str, signature: &str) -> bool {
        self.sign(data) == signature
    }

    pub fn private_key_hex(&self) -> String {
        hex::encode(self.private_key)
    }
}
