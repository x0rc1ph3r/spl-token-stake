#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount, Transfer},
};

declare_id!("3UR9hV5qeBQohaiAXqEAj54hk846yvX9qMhGNLfz4RXU");

#[program]
pub mod vesting {
    use super::*;
    use anchor_spl::token;

    pub fn lock(
        ctx: Context<Lock>,
        amount: u64,
    ) -> Result<()> {
        let mint = &ctx.accounts.mint;
        let signer = &ctx.accounts.signer;
        let vault = &ctx.accounts.vault;
        let signer_ata = &ctx.accounts.signer_ata;
        let token_program = &ctx.accounts.token_program;
        let user_info = &mut ctx.accounts.user_info;

        let transfer = Transfer {
            from: signer_ata.to_account_info(),
            to: vault.to_account_info(),
            authority: signer.to_account_info(),
        };
        let transfer_context = CpiContext::new(token_program.to_account_info(), transfer);
        token::transfer(transfer_context, amount)?;

        user_info.mint = mint.key();
        user_info.amount_locked = user_info.amount_locked.checked_add(amount).unwrap();
        user_info.bump = ctx.bumps.user_info;

        Ok(())
    }

    pub fn unlock(ctx: Context<Unlock>, amount: u64) -> Result<()> {
        let user_info = &mut ctx.accounts.user_info;
        let vault = &ctx.accounts.vault;
        let receiver_ata = &ctx.accounts.receiver_ata;
        let token_program = &ctx.accounts.token_program;

        user_info.amount_locked.checked_sub(amount).ok_or(CustomError::NoTokensToUnlock)?;

        let seeds = [b"vault".as_ref(), vault.mint.as_ref(), &[ctx.bumps.vault]];
        let signer = &[&seeds[..]];
        let transfer = Transfer {
            from: vault.to_account_info(),
            to: receiver_ata.to_account_info(),
            authority: vault.to_account_info(),
        };
        let token_transfer_context =
            CpiContext::new_with_signer(token_program.to_account_info(), transfer, signer);
        token::transfer(token_transfer_context, amount)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Lock<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init_if_needed,
        token::mint = mint,
        token::authority = vault,
        payer = signer,
        seeds=[b"vault".as_ref(), mint.key().as_ref()],
        bump,
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = signer,
        space = 8 + UserInfo::INIT_SPACE,
        seeds=[b"user_info", signer.key().as_ref(), mint.key().as_ref()],
        bump,
    )]
    pub user_info: Account<'info, UserInfo>,

    #[account(
        mut,
        constraint = signer_ata.owner.key() == signer.key(),
        constraint = signer_ata.mint.key() == mint.key(),
    )]
    pub signer_ata: Account<'info, TokenAccount>,

    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Unlock<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        constraint = vault.mint == mint.key(),
        seeds=[b"vault".as_ref(), mint.key().as_ref()],
        bump,
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        associated_token::mint = mint,
        associated_token::authority = signer,
        payer = signer,
    )]
    pub receiver_ata: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds=[b"user_info", signer.key().as_ref(), mint.key().as_ref()],
        bump,
    )]
    pub user_info: Account<'info, UserInfo>,

    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct UserInfo {
    mint: Pubkey,
    amount_locked: u64,
    bump: u8,
}

#[error_code]
pub enum CustomError {
    #[msg("No tokens to unlock")]
    NoTokensToUnlock,
}
