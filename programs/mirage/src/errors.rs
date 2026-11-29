use anchor_lang::prelude::*;

#[error_code]
pub enum MirageError {
    #[msg("Note has already been spent")]
    NoteAlreadySpent,
    #[msg("Invalid commitment")]
    InvalidCommitment,
    #[msg("Pool is paused")]
    PoolPaused,
    #[msg("Insufficient liquidity")]
    InsufficientLiquidity,
    #[msg("Proof verification failed")]
    ProofVerificationFailed,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Amount below minimum")]
    ZeroAmount,
}
