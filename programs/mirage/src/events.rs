use anchor_lang::prelude::*;

#[event]
pub struct PoolCreated {
    pub pool: Pubkey,
    pub denomination: u64,
    pub fee_bps: u16,
}

#[event]
pub struct Deposit {
    pub commitment: [u8; 32],
    pub leaf_index: u64,
    pub slot: u64,
}

#[event]
pub struct Withdraw {
    pub nullifier_hash: [u8; 32],
    pub recipient: Pubkey,
    pub payout: u64,
    pub fee: u64,
}
