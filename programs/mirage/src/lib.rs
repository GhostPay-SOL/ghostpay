use anchor_lang::prelude::*;

declare_id!("ywFfigHHQdNXqW1ntb9T17vwiJozcmEfX1ewUW4vwJhf");

pub mod state;
pub mod errors;
use state::*;
use errors::MirageError;

#[program]
pub mod mirage {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        // TODO
        Ok(())
    }

    pub fn create_pool(ctx: Context<CreatePool>, denomination: u64) -> Result<()> {
        // TODO
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, commitment: [u8; 32]) -> Result<()> {
        // TODO
        Ok(())
    }

    pub fn transfer(ctx: Context<Transfer>, nullifier: [u8; 32], new_commitment: [u8; 32]) -> Result<()> {
        // TODO
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, proof: Vec<u8>) -> Result<()> {
        // TODO
        Ok(())
    }

    pub fn set_pause(ctx: Context<SetPause>, paused: bool) -> Result<()> {
        // TODO
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    /// CHECK: pool state, created in handler
    #[account(mut)]
    pub pool: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    /// CHECK: vault token account
    #[account(mut)]
    pub vault: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,
    /// CHECK: pool
    #[account(mut)]
    pub pool: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    pub relayer: Signer<'info>,
    /// CHECK: note account
    #[account(mut)]
    pub note: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub recipient: Signer<'info>,
    /// CHECK: vault
    #[account(mut)]
    pub vault: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct SetPause<'info> {
    pub authority: Signer<'info>,
    /// CHECK: pool
    #[account(mut)]
    pub pool: AccountInfo<'info>,
}






