mod block;
mod blockchain;
mod transaction;
mod wallet;

use blockchain::Blockchain;
use clap::Parser;
use transaction::Transaction;
use wallet::Wallet;

#[derive(Parser)]
#[command(name = "rust_blockchain")]
#[command(about = "A toy blockchain for learning Rust + Web3 concepts")]
struct Cli {
    /// Proof-of-work difficulty: number of leading zero hex chars required.
    /// Higher = slower to mine. 4-5 is a good balance for a demo.
    #[arg(short, long, default_value_t = 4)]
    difficulty: usize,
}

fn main() {
    let cli = Cli::parse();

    println!("=== Rust Toy Blockchain Demo ===\n");

    // 1. Create wallets (like generating a MetaMask account).
    let alice = Wallet::new();
    let bob = Wallet::new();
    let miner = Wallet::new();

    println!("Alice's address: {}", alice.address);
    println!("Bob's address:   {}", bob.address);
    println!("Miner's address: {}\n", miner.address);

    // 2. Spin up the chain.
    let mut chain = Blockchain::new(cli.difficulty);

    // 3. Alice sends Bob some coins, signing the tx with her private key.
    let mut tx = Transaction::new(&alice.address, &bob.address, 10.0);
    tx.sign(&alice);
    let sig_ok = alice.verify(&tx.hash(), tx.signature.as_ref().unwrap());
    println!("Alice signs tx: send 10.0 -> Bob   (signature valid? {sig_ok})");
    chain.add_transaction(tx);

    println!("\nMining block 1 at difficulty {}...", cli.difficulty);
    chain.mine_pending_transactions(&miner.address);

    // 4. Bob sends some back.
    let mut tx2 = Transaction::new(&bob.address, &alice.address, 3.0);
    tx2.sign(&bob);
    let sig_ok2 = bob.verify(&tx2.hash(), tx2.signature.as_ref().unwrap());
    println!("\nBob signs tx: send 3.0 -> Alice    (signature valid? {sig_ok2})");
    chain.add_transaction(tx2);

    println!("\nMining block 2...");
    chain.mine_pending_transactions(&miner.address);

    // 5. Print the whole chain.
    println!("\n=== Chain State ===");
    for block in &chain.chain {
        println!("{block}");
    }

    println!("Balances:");
    println!("  Alice: {}", chain.get_balance(&alice.address));
    println!("  Bob:   {}", chain.get_balance(&bob.address));
    println!("  Miner: {}", chain.get_balance(&miner.address));

    println!("\nIs chain valid? {}", chain.is_valid());

    // 6. Tamper with history and show validation catches it.
    println!("\n--- Tampering with block 1's transaction amount ---");
    chain.chain[1].transactions[0].amount = 999.0;
    println!("Is chain valid now? {}", chain.is_valid());
}
