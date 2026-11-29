use anchor_lang::prelude::*;

#[account]
pub struct Pool {
    pub authority: Pubkey,
    pub denomination: u64,
    pub fee_bps: u16,
    pub leaf_count: u64,
    pub paused: bool,
    pub bump: u8,
}

#[account]
pub struct Note {
    pub commitment: [u8; 32],
    pub leaf_index: u64,
    pub spent: bool,
}

#[account]
pub struct Nullifier {
    pub hash: [u8; 32],
    pub spent_at: i64,
}
