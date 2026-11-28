use anchor_lang::prelude::*;

#[account]
pub struct Pool {
    pub denomination: u64,
    pub fee_bps: u16,
    pub paused: bool,
    pub bump: u8,
}

#[account]
pub struct Note {
    pub commitment: [u8; 32],
    pub leaf_index: u64,
    pub spent: bool,
}





