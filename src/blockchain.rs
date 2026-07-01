use crate::block::Block;
use crate::transaction::Transaction;

pub struct Blockchain {
    pub chain: Vec<Block>,
    pub difficulty: usize,
    pub pending_transactions: Vec<Transaction>,
    pub mining_reward: f64,
}

impl Blockchain {
    pub fn new(difficulty: usize) -> Self {
        let genesis = Block::new(0, vec![], "0".repeat(64));
        Blockchain {
            chain: vec![genesis],
            difficulty,
            pending_transactions: vec![],
            mining_reward: 50.0,
        }
    }

    pub fn latest_block(&self) -> &Block {
        self.chain.last().expect("chain always has a genesis block")
    }

    pub fn add_transaction(&mut self, tx: Transaction) {
        self.pending_transactions.push(tx);
    }

    /// Mine all pending transactions into a new block, then reward the miner
    /// with a fresh "SYSTEM" transaction (this is how new coins enter
    /// circulation in a real proof-of-work chain).
    pub fn mine_pending_transactions(&mut self, miner_address: &str) {
        let reward_tx = Transaction::new("SYSTEM", miner_address, self.mining_reward);

        let mut txs = std::mem::take(&mut self.pending_transactions);
        txs.push(reward_tx);

        let mut block = Block::new(
            self.latest_block().index + 1,
            txs,
            self.latest_block().hash.clone(),
        );
        block.mine(self.difficulty);

        println!("  -> mined block #{} (hash: {})", block.index, block.hash);
        self.chain.push(block);
    }

    /// Recompute a balance by replaying every transaction in the chain.
    /// Real chains use this exact "replay the ledger" approach.
    pub fn get_balance(&self, address: &str) -> f64 {
        let mut balance = 0.0;
        for block in &self.chain {
            for tx in &block.transactions {
                if tx.from == address {
                    balance -= tx.amount;
                }
                if tx.to == address {
                    balance += tx.amount;
                }
            }
        }
        balance
    }

    /// Walk the chain checking that (a) each block's stored hash matches
    /// what it should hash to, and (b) each block correctly links to the
    /// previous one. This is what makes tampering detectable.
    pub fn is_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            if current.hash != current.calculate_hash() {
                return false;
            }
            if current.prev_hash != previous.hash {
                return false;
            }
        }
        true
    }
}
