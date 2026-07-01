# Rust Toy Blockchain

A small, from-scratch blockchain in Rust — built to teach you Rust while
touching the core ideas behind Web3 (wallets, signing, hashing, proof-of-work,
tamper detection).

## Run it

```bash
cargo run
cargo run -- --difficulty 5   # harder proof-of-work, takes longer to mine
```

## What it does

1. Creates three wallets (Alice, Bob, a miner) — each gets a random private
   key and a derived public "address".
2. Alice signs and sends Bob some coins; the transaction goes into the
   pending pool.
3. The miner "mines" a block: repeatedly hashing until the hash has enough
   leading zeros (proof-of-work), then gets a reward transaction.
4. Repeats with Bob sending coins back.
5. Prints the whole chain and each wallet's balance (computed by replaying
   every transaction — exactly how real chains compute balances).
6. Validates the chain, then tampers with old data and validates again to
   show the tampering gets caught.

## Project layout

```
src/
  wallet.rs       key generation, signing, verification
  transaction.rs  transaction struct + hashing/signing
  block.rs        block struct + proof-of-work mining
  blockchain.rs   chain of blocks, balances, validation
  main.rs         CLI entry point, wires it all together
```

## Rust concepts you'll see in the code

- **Ownership & borrowing** — `&self` vs `&mut self`, `std::mem::take`
- **Structs & impl blocks** — `Wallet`, `Transaction`, `Block`, `Blockchain`
- **Traits** — custom `Display` impl for `Block` so `println!("{block}")` works
- **Modules** — splitting code across files with `mod` / `use`
- **Derive macros** — `#[derive(Serialize, Deserialize)]` from `serde`
- **Option<T>** — `signature: Option<String>` (a tx starts unsigned)
- **Pattern matching / iterators** — the balance-replay loop, `for` loops
- **External crates** — `sha2` (hashing), `hmac` (signing), `rand`
  (randomness), `clap` (CLI parsing), `chrono` (timestamps)

## An honest caveat about the crypto

Real Web3 wallets (MetaMask, a Bitcoin wallet, etc.) use **asymmetric**
cryptography — ECDSA on secp256k1, or EdDSA on ed25519 — so anyone can verify
a signature using only your *public* key, without ever touching your private
key.

This project uses HMAC, which is *symmetric*: `verify()` here only works
because the `Wallet` struct still has the private key sitting right there.
That's a shortcut to keep the dependency list light and buildable on an older
Rust toolchain. It's fine for learning signing/hashing mechanics, but it is
**not** how production systems work.

To make this "real," swap `wallet.rs` to use a crate like `ed25519-dalek` or
`k256`, and change `Wallet` to hold a keypair (private + public), with
`sign()` using the private key and a free-standing `verify(public_key, data,
signature)` function that doesn't need the `Wallet` at all. That one change
is a great next exercise.

## Ideas to extend this further

- Persist the chain to a JSON file with `serde_json` so it survives between
  runs (`cargo run -- --load chain.json`)
- Add a `clap` subcommand structure (`wallet new`, `tx send`, `mine`) instead
  of one fixed demo flow
- Add transaction fees and let miners prioritize by fee
- Swap the naive `Vec<Block>` scan for a proper UTXO or account-based model
- Add a merkle root over transactions instead of hashing the whole list
- Write unit tests (`#[cfg(test)]`) for `Block::mine` and `Blockchain::is_valid`
