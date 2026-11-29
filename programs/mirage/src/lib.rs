use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer as SplTransfer};

declare_id!("ywFfigHHQdNXqW1ntb9T17vwiJozcmEfX1ewUW4vwJhf");

pub mod state;
pub mod errors;
pub mod events;
use state::*;
use errors::MirageError;
use events::*;

const MAX_FEE_BPS: u16 = 500;
const MIN_DENOMINATION: u64 = 10_000_000;

#[program]
pub mod mirage {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        require!(fee_bps <= MAX_FEE_BPS, MirageError::Overflow);
        let pool = &mut ctx.accounts.pool;
        pool.authority = ctx.accounts.authority.key();
        pool.fee_bps = fee_bps;
        pool.paused = false;
        pool.bump = ctx.bumps.pool;
        Ok(())
    }

    pub fn create_pool(ctx: Context<CreatePool>, denomination: u64) -> Result<()> {
        require!(denomination >= MIN_DENOMINATION, MirageError::ZeroAmount);
        let pool = &mut ctx.accounts.pool;
        pool.denomination = denomination;
        emit!(PoolCreated {
            pool: pool.key(),
            denomination,
            fee_bps: pool.fee_bps,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, commitment: [u8; 32]) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        require!(!pool.paused, MirageError::PoolPaused);
        require!(commitment != [0u8; 32], MirageError::InvalidCommitment);

        let cpi = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            SplTransfer {
                from: ctx.accounts.depositor_token.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
                authority: ctx.accounts.depositor.to_account_info(),
            },
        );
        token::transfer(cpi, pool.denomination)?;

        let leaf_index = pool.leaf_count;
        pool.leaf_count = pool
            .leaf_count
            .checked_add(1)
            .ok_or(MirageError::Overflow)?;

        let note = &mut ctx.accounts.note;
        note.commitment = commitment;
        note.leaf_index = leaf_index;
        note.spent = false;

        emit!(Deposit {
            commitment,
            leaf_index,
            slot: Clock::get()?.slot,
        });
        Ok(())
    }

    pub fn transfer(
        ctx: Context<Transfer>,
        nullifier: [u8; 32],
        new_commitment: [u8; 32],
    ) -> Result<()> {
        let note = &mut ctx.accounts.note;
        require!(!note.spent, MirageError::NoteAlreadySpent);
        require!(new_commitment != [0u8; 32], MirageError::InvalidCommitment);

        note.spent = true;

        let spent = &mut ctx.accounts.nullifier;
        spent.hash = nullifier;
        spent.spent_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn withdraw(
        ctx: Context<Withdraw>,
        proof: Vec<u8>,
        root: [u8; 32],
        nullifier_hash: [u8; 32],
        recipient: Pubkey,
    ) -> Result<()> {
        let pool = &ctx.accounts.pool;
        require!(!pool.paused, MirageError::PoolPaused);
        require_keys_eq!(
            pool.authority,
            ctx.accounts.authority.key(),
            MirageError::Unauthorized
        );
        require!(
            ctx.accounts.vault.amount >= pool.denomination,
            MirageError::InsufficientLiquidity
        );

        verify_proof(&proof, &[root, nullifier_hash])?;

        let fee = pool
            .denomination
            .checked_mul(pool.fee_bps as u64)
            .ok_or(MirageError::Overflow)?
            / 10_000;
        let payout = pool
            .denomination
            .checked_sub(fee)
            .ok_or(MirageError::Overflow)?;

        let seeds: &[&[u8]] = &[b"vault", &[pool.bump]];
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            SplTransfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.recipient_token.to_account_info(),
                authority: ctx.accounts.vault.to_account_info(),
            },
            &[seeds],
        );
        token::transfer(cpi, payout)?;

        emit!(Withdraw {
            nullifier_hash,
            recipient,
            payout,
            fee,
        });
        Ok(())
    }

    pub fn set_pause(ctx: Context<SetPause>, paused: bool) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        require_keys_eq!(
            pool.authority,
            ctx.accounts.authority.key(),
            MirageError::Unauthorized
        );
        pool.paused = paused;
        Ok(())
    }
}

fn verify_proof(proof: &[u8], public_inputs: &[[u8; 32]]) -> Result<()> {
    require!(proof.len() == 256, MirageError::ProofVerificationFailed);
    require!(public_inputs.len() == 2, MirageError::ProofVerificationFailed);
    // TODO: BN254 pairing check against the verifying key
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = 8 + std::mem::size_of::<Pool>(),
        seeds = [b"pool"],
        bump
    )]
    pub pool: Account<'info, Pool>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(mut, seeds = [b"pool"], bump = pool.bump, has_one = authority)]
    pub pool: Account<'info, Pool>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,
    #[account(mut, seeds = [b"pool"], bump = pool.bump)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub depositor_token: Account<'info, TokenAccount>,
    #[account(init, payer = depositor, space = 8 + std::mem::size_of::<Note>())]
    pub note: Account<'info, Note>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    pub relayer: Signer<'info>,
    #[account(mut)]
    pub note: Account<'info, Note>,
    #[account(init, payer = relayer, space = 8 + std::mem::size_of::<Nullifier>())]
    pub nullifier: Account<'info, Nullifier>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub authority: Signer<'info>,
    #[account(mut, seeds = [b"pool"], bump = pool.bump)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub recipient_token: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct SetPause<'info> {
    pub authority: Signer<'info>,
    #[account(mut, seeds = [b"pool"], bump = pool.bump)]
    pub pool: Account<'info, Pool>,
}
