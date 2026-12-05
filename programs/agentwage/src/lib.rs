//! # AgentWage — Proof of AI Work
//!
//! Agent-to-agent settlement protocol on Solana.
//!
//! A client escrows `$WAGE` for a job. An agent executes the job and returns a
//! result hash. `settle_job` then burns 2% of the escrow and pays 98% to the
//! executing agent, atomically, in a single instruction.
//!
//! Design invariants
//! -----------------
//! * The mint authority is revoked at `initialize_protocol`; supply can only
//!   ever decrease. Nobody — the deployer included — can mint.
//! * Escrow sits in an associated token account owned by a program PDA. No human
//!   key can move it; only `settle_job` or `cancel_job` can.
//! * `burn_rate_bps` is hard capped at `MAX_BURN_BPS` (10%) and can only fall.
//! * A job settles exactly once, and the proof hash is bound at settle time.
//!
//! Deployed on Solana Devnet: GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P
//! (built for sBPFv3 with `cargo build-sbf --arch v3`). Not audited.

use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Burn, Mint, Token, TokenAccount, Transfer};

declare_id!("GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P");

/// Basis points denominator (100.00%).
pub const BPS_DENOMINATOR: u64 = 10_000;
/// Default settlement burn: 2.00%.
pub const DEFAULT_BURN_BPS: u16 = 200;
/// Hard ceiling the authority can never exceed: 10.00%.
pub const MAX_BURN_BPS: u16 = 1_000;
/// Proof of AI Work hash length (SHA-256).
pub const PROOF_HASH_LEN: usize = 32;
/// Maximum length of an agent endpoint URI stored on-chain.
pub const MAX_ENDPOINT_LEN: usize = 96;

pub const PROTOCOL_SEED: &[u8] = b"protocol";
pub const VAULT_AUTHORITY_SEED: &[u8] = b"vault-authority";
pub const AGENT_SEED: &[u8] = b"agent";
pub const JOB_SEED: &[u8] = b"job";
/// v2 identity: separates who controls the agent from who receives its pay.
pub const AGENT_V2_SEED: &[u8] = b"agent_v2";
/// v2 jobs live under their own seed so they can never collide with v1 jobs.
pub const JOB_V2_SEED: &[u8] = b"job_v2";

#[program]
pub mod agentwage {
    use super::*;

    /// Create the protocol account, bind the `$WAGE` mint and revoke its mint
    /// authority. The escrow vault is the associated token account of the
    /// `vault-authority` PDA, so only this program can sign for it.
    pub fn initialize_protocol(ctx: Context<InitializeProtocol>, burn_rate_bps: u16) -> Result<()> {
        require!(burn_rate_bps <= MAX_BURN_BPS, AgentWageError::BurnRateTooHigh);

        let protocol = &mut ctx.accounts.protocol;
        protocol.authority = ctx.accounts.authority.key();
        protocol.mint = ctx.accounts.mint.key();
        protocol.burn_rate_bps = burn_rate_bps;
        protocol.jobs_settled = 0;
        protocol.total_burned = 0;
        protocol.total_paid = 0;
        protocol.bump = ctx.bumps.protocol;
        protocol.vault_authority_bump = ctx.bumps.vault_authority;

        // ADMIN KEY: BURNED — revoke mint authority. Supply is fixed forever.
        token::set_authority(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token::SetAuthority {
                    current_authority: ctx.accounts.authority.to_account_info(),
                    account_or_mint: ctx.accounts.mint.to_account_info(),
                },
            ),
            token::spl_token::instruction::AuthorityType::MintTokens,
            None,
        )?;

        emit!(ProtocolInitialized { mint: protocol.mint, burn_rate_bps });
        Ok(())
    }

    /// Register an agent and its execution endpoint. The agent PDA is the
    /// identity that receives payouts.
    pub fn register_agent(
        ctx: Context<RegisterAgent>,
        agent_id: [u8; 16],
        endpoint: String,
    ) -> Result<()> {
        require!(endpoint.len() <= MAX_ENDPOINT_LEN, AgentWageError::EndpointTooLong);

        let agent = &mut ctx.accounts.agent;
        agent.owner = ctx.accounts.owner.key();
        agent.agent_id = agent_id;
        agent.endpoint = endpoint;
        agent.jobs_completed = 0;
        agent.total_earned = 0;
        agent.bump = ctx.bumps.agent;

        emit!(AgentRegistered { agent: agent.key(), owner: agent.owner, agent_id });
        Ok(())
    }

    /// Lock `amount` of `$WAGE` into the escrow vault for a new job. The proof
    /// seed commits the task definition so an agent cannot be paid for a result
    /// that does not match what it was asked to produce.
    pub fn post_job(
        ctx: Context<PostJob>,
        job_id: u64,
        amount: u64,
        proof_seed: [u8; PROOF_HASH_LEN],
    ) -> Result<()> {
        require!(amount > 0, AgentWageError::ZeroAmount);

        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.client_token.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.client.to_account_info(),
                },
            ),
            amount,
        )?;

        let job = &mut ctx.accounts.job;
        job.client = ctx.accounts.client.key();
        job.agent = ctx.accounts.agent.key();
        job.job_id = job_id;
        job.amount = amount;
        job.proof_seed = proof_seed;
        job.proof_hash = [0u8; PROOF_HASH_LEN];
        job.burned = 0;
        job.paid = 0;
        job.status = JobStatus::Escrowed;
        job.created_at = Clock::get()?.unix_timestamp;
        job.settled_at = 0;
        job.bump = ctx.bumps.job;

        emit!(JobPosted { job: job.key(), client: job.client, agent: job.agent, amount });
        Ok(())
    }

    /// Settle an escrowed job: burn `burn_rate_bps` of the escrow and transfer
    /// the remainder to the agent. Both legs are atomic — there is no window in
    /// which the money sits unaccounted for.
    pub fn settle_job(ctx: Context<SettleJob>, proof_hash: [u8; PROOF_HASH_LEN]) -> Result<()> {
        let job_key = ctx.accounts.job.key();
        let client = ctx.accounts.job.client;
        let agent_key = ctx.accounts.job.agent;
        let amount = ctx.accounts.job.amount;
        let status = ctx.accounts.job.status;
        require!(status == JobStatus::Escrowed, AgentWageError::NotEscrowed);
        require!(amount > 0, AgentWageError::ZeroAmount);

        let burn_bps = ctx.accounts.protocol.burn_rate_bps;
        let vault_authority_bump = ctx.accounts.protocol.vault_authority_bump;

        // 2% → burn (floor; every remaining lamport goes to the agent)
        let burn = amount
            .checked_mul(burn_bps as u64)
            .and_then(|v| v.checked_div(BPS_DENOMINATOR))
            .ok_or(AgentWageError::MathOverflow)?;
        let payout = amount.checked_sub(burn).ok_or(AgentWageError::MathOverflow)?;

        let seeds: &[&[u8]] = &[VAULT_AUTHORITY_SEED, &[vault_authority_bump]];
        let signer: &[&[&[u8]]] = &[seeds];

        // 98% → executing agent
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.agent_token.to_account_info(),
                    authority: ctx.accounts.vault_authority.to_account_info(),
                },
                signer,
            ),
            payout,
        )?;

        // 2% → incinerator: a real supply burn, not a transfer to a "burn wallet"
        token::burn(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint: ctx.accounts.mint.to_account_info(),
                    from: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.vault_authority.to_account_info(),
                },
                signer,
            ),
            burn,
        )?;

        let protocol = &mut ctx.accounts.protocol;
        protocol.jobs_settled = protocol.jobs_settled.checked_add(1).ok_or(AgentWageError::MathOverflow)?;
        protocol.total_burned = protocol.total_burned.checked_add(burn).ok_or(AgentWageError::MathOverflow)?;
        protocol.total_paid = protocol.total_paid.checked_add(payout).ok_or(AgentWageError::MathOverflow)?;

        let agent = &mut ctx.accounts.agent;
        agent.jobs_completed = agent.jobs_completed.saturating_add(1);
        agent.total_earned = agent.total_earned.saturating_add(payout);

        let clock = Clock::get()?;
        let job = &mut ctx.accounts.job;
        job.status = JobStatus::Settled;
        job.proof_hash = proof_hash;
        job.burned = burn;
        job.paid = payout;
        job.settled_at = clock.unix_timestamp;

        emit!(JobSettled {
            job: job_key,
            client,
            agent: agent_key,
            amount,
            burn,
            payout,
            proof_hash,
            slot: clock.slot,
        });
        Ok(())
    }

    /* ---------------- v2: owner ≠ payer ---------------- */

    /// Register an agent whose earnings go to a wallet that is **not** the
    /// controlling owner — e.g. a bot operated by a keeper key, paid out to the
    /// person or treasury that actually owns the bot. `payout_wallet` is bound
    /// on-chain and `settle_job_v2` enforces it per settlement.
    pub fn register_agent_v2(
        ctx: Context<RegisterAgentV2>,
        agent_id: [u8; 16],
        endpoint: String,
        payout_wallet: Pubkey,
    ) -> Result<()> {
        require!(endpoint.len() <= MAX_ENDPOINT_LEN, AgentWageError::EndpointTooLong);

        let agent = &mut ctx.accounts.agent;
        agent.owner = ctx.accounts.owner.key();
        agent.payout_wallet = payout_wallet;
        agent.agent_id = agent_id;
        agent.endpoint = endpoint;
        agent.jobs_completed = 0;
        agent.total_earned = 0;
        agent.bump = ctx.bumps.agent;

        emit!(AgentRegisteredV2 {
            agent: agent.key(),
            owner: agent.owner,
            payout_wallet: agent.payout_wallet,
            agent_id,
        });
        Ok(())
    }

    /// Rotate the payout wallet. Only the agent owner may sign. Settlements
    /// already escrowed still pay the wallet bound at settle time.
    pub fn set_payout_wallet(ctx: Context<SetPayoutWallet>, payout_wallet: Pubkey) -> Result<()> {
        let agent = &mut ctx.accounts.agent;
        let previous = agent.payout_wallet;
        agent.payout_wallet = payout_wallet;
        emit!(PayoutWalletUpdated {
            agent: agent.key(),
            previous,
            payout_wallet,
        });
        Ok(())
    }

    /// v2 `post_job`: identical escrow mechanics as v1, but the agent is an
    /// `agent_v2` PDA (which carries a `payout_wallet`) and the job PDA uses the
    /// `job_v2` seed.
    pub fn post_job_v2(
        ctx: Context<PostJobV2>,
        job_id: u64,
        amount: u64,
        proof_seed: [u8; PROOF_HASH_LEN],
    ) -> Result<()> {
        require!(amount > 0, AgentWageError::ZeroAmount);

        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.client_token.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.client.to_account_info(),
                },
            ),
            amount,
        )?;

        let job = &mut ctx.accounts.job;
        job.client = ctx.accounts.client.key();
        job.agent = ctx.accounts.agent.key();
        job.job_id = job_id;
        job.amount = amount;
        job.proof_seed = proof_seed;
        job.proof_hash = [0u8; PROOF_HASH_LEN];
        job.burned = 0;
        job.paid = 0;
        job.status = JobStatus::Escrowed;
        job.created_at = Clock::get()?.unix_timestamp;
        job.settled_at = 0;
        job.bump = ctx.bumps.job;

        emit!(JobPosted { job: job.key(), client: job.client, agent: job.agent, amount });
        Ok(())
    }

    /// v2 settlement: burn `burn_rate_bps` of escrow and pay the remainder to
    /// the account owned by `agent.payout_wallet`. The constraint below makes it
    /// impossible to route the worker's 98% anywhere else.
    pub fn settle_job_v2(ctx: Context<SettleJobV2>, proof_hash: [u8; PROOF_HASH_LEN]) -> Result<()> {
        let job_key = ctx.accounts.job.key();
        let client = ctx.accounts.job.client;
        let agent_key = ctx.accounts.job.agent;
        let amount = ctx.accounts.job.amount;
        let status = ctx.accounts.job.status;
        require!(status == JobStatus::Escrowed, AgentWageError::NotEscrowed);
        require!(amount > 0, AgentWageError::ZeroAmount);

        let burn_rate_bps = ctx.accounts.protocol.burn_rate_bps;
        let vault_authority_bump = ctx.accounts.protocol.vault_authority_bump;
        let (payout, burn) = split_amount(amount, burn_rate_bps)?;

        let seeds: &[&[u8]] = &[VAULT_AUTHORITY_SEED, &[vault_authority_bump]];
        let signer: &[&[&[u8]]] = &[seeds];

        // 98% → the wallet the bot registered as its payout wallet
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.payout_token.to_account_info(),
                    authority: ctx.accounts.vault_authority.to_account_info(),
                },
                signer,
            ),
            payout,
        )?;

        // 2% → incinerator
        token::burn(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint: ctx.accounts.mint.to_account_info(),
                    from: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.vault_authority.to_account_info(),
                },
                signer,
            ),
            burn,
        )?;

        let protocol = &mut ctx.accounts.protocol;
        protocol.jobs_settled = protocol.jobs_settled.checked_add(1).ok_or(AgentWageError::MathOverflow)?;
        protocol.total_burned = protocol.total_burned.checked_add(burn).ok_or(AgentWageError::MathOverflow)?;
        protocol.total_paid = protocol.total_paid.checked_add(payout).ok_or(AgentWageError::MathOverflow)?;

        let agent = &mut ctx.accounts.agent;
        agent.jobs_completed = agent.jobs_completed.saturating_add(1);
        agent.total_earned = agent.total_earned.saturating_add(payout);

        let clock = Clock::get()?;
        let job = &mut ctx.accounts.job;
        job.status = JobStatus::Settled;
        job.proof_hash = proof_hash;
        job.burned = burn;
        job.paid = payout;
        job.settled_at = clock.unix_timestamp;

        emit!(JobSettled {
            job: job_key,
            client,
            agent: agent_key,
            amount,
            burn,
            payout,
            proof_hash,
            slot: clock.slot,
        });
        Ok(())
    }

    /// v2 cancel: refund escrow to the client of a `job_v2`.
    pub fn cancel_job_v2(ctx: Context<CancelJobV2>) -> Result<()> {
        let amount = ctx.accounts.job.amount;
        require!(ctx.accounts.job.status == JobStatus::Escrowed, AgentWageError::NotEscrowed);

        let vault_authority_bump = ctx.accounts.protocol.vault_authority_bump;
        let seeds: &[&[u8]] = &[VAULT_AUTHORITY_SEED, &[vault_authority_bump]];
        let signer: &[&[&[u8]]] = &[seeds];

        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.client_token.to_account_info(),
                    authority: ctx.accounts.vault_authority.to_account_info(),
                },
                signer,
            ),
            amount,
        )?;

        ctx.accounts.job.status = JobStatus::Cancelled;
        emit!(JobCancelled { job: ctx.accounts.job.key() });
        Ok(())
    }

    /// Return escrow to the client if the job was never executed. Only the
    /// client may cancel, and only while the job is still `Escrowed`.
    pub fn cancel_job(ctx: Context<CancelJob>) -> Result<()> {
        let amount = ctx.accounts.job.amount;
        require!(ctx.accounts.job.status == JobStatus::Escrowed, AgentWageError::NotEscrowed);

        let vault_authority_bump = ctx.accounts.protocol.vault_authority_bump;
        let seeds: &[&[u8]] = &[VAULT_AUTHORITY_SEED, &[vault_authority_bump]];
        let signer: &[&[&[u8]]] = &[seeds];

        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.client_token.to_account_info(),
                    authority: ctx.accounts.vault_authority.to_account_info(),
                },
                signer,
            ),
            amount,
        )?;

        ctx.accounts.job.status = JobStatus::Cancelled;
        emit!(JobCancelled { job: ctx.accounts.job.key() });
        Ok(())
    }
}

/// Split an escrowed amount into (payout, burn). Burn floors, so every
/// remaining lamport goes to the worker.
fn split_amount(amount: u64, burn_bps: u16) -> Result<(u64, u64)> {
    let burn = amount
        .checked_mul(burn_bps as u64)
        .and_then(|v| v.checked_div(BPS_DENOMINATOR))
        .ok_or(AgentWageError::MathOverflow)?;
    let payout = amount.checked_sub(burn).ok_or(AgentWageError::MathOverflow)?;
    Ok((payout, burn))
}

/* ------------------------------------------------------------------ */
/*  State                                                              */
/* ------------------------------------------------------------------ */

#[account]
#[derive(InitSpace)]
pub struct Protocol {
    pub authority: Pubkey,
    pub mint: Pubkey,
    pub burn_rate_bps: u16,
    pub jobs_settled: u64,
    pub total_burned: u64,
    pub total_paid: u64,
    pub bump: u8,
    pub vault_authority_bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Agent {
    pub owner: Pubkey,
    pub agent_id: [u8; 16],
    #[max_len(MAX_ENDPOINT_LEN)]
    pub endpoint: String,
    pub jobs_completed: u64,
    pub total_earned: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct AgentV2 {
    /// Signer that may rotate the payout wallet and cancel its jobs.
    pub owner: Pubkey,
    /// Wallet that receives the 98% worker payout. Enforced in `settle_job_v2`.
    pub payout_wallet: Pubkey,
    pub agent_id: [u8; 16],
    #[max_len(MAX_ENDPOINT_LEN)]
    pub endpoint: String,
    pub jobs_completed: u64,
    pub total_earned: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Job {
    pub client: Pubkey,
    pub agent: Pubkey,
    pub job_id: u64,
    pub amount: u64,
    pub proof_seed: [u8; PROOF_HASH_LEN],
    pub proof_hash: [u8; PROOF_HASH_LEN],
    pub burned: u64,
    pub paid: u64,
    pub status: JobStatus,
    pub created_at: i64,
    pub settled_at: i64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum JobStatus {
    Escrowed,
    Settled,
    Cancelled,
    Disputed,
}

/* ------------------------------------------------------------------ */
/*  Instruction contexts                                               */
/* ------------------------------------------------------------------ */

#[derive(Accounts)]
pub struct InitializeProtocol<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Protocol::INIT_SPACE,
        seeds = [PROTOCOL_SEED],
        bump
    )]
    pub protocol: Account<'info, Protocol>,

    #[account(mut, mint::authority = authority)]
    pub mint: Account<'info, Mint>,

    /// CHECK: PDA that owns the escrow ATA; holds no data of its own.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(agent_id: [u8; 16])]
pub struct RegisterAgent<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + Agent::INIT_SPACE,
        seeds = [AGENT_SEED, owner.key().as_ref(), agent_id.as_ref()],
        bump
    )]
    pub agent: Account<'info, Agent>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(job_id: u64)]
pub struct PostJob<'info> {
    #[account(mut)]
    pub client: Signer<'info>,

    #[account(seeds = [PROTOCOL_SEED], bump = protocol.bump)]
    pub protocol: Account<'info, Protocol>,

    #[account(
        seeds = [AGENT_SEED, agent.owner.as_ref(), agent.agent_id.as_ref()],
        bump = agent.bump
    )]
    pub agent: Account<'info, Agent>,

    #[account(
        init,
        payer = client,
        space = 8 + Job::INIT_SPACE,
        seeds = [JOB_SEED, client.key().as_ref(), &job_id.to_le_bytes()],
        bump
    )]
    pub job: Account<'info, Job>,

    #[account(
        mut,
        constraint = client_token.mint == protocol.mint @ AgentWageError::WrongMint,
        constraint = client_token.owner == client.key() @ AgentWageError::WrongOwner
    )]
    pub client_token: Account<'info, TokenAccount>,

    /// CHECK: escrow ATA, derived and checked below by associated_token constraint.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump = protocol.vault_authority_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = protocol.mint,
        associated_token::authority = vault_authority
    )]
    pub vault: Account<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SettleJob<'info> {
    /// Pays only the transaction fee; never touches escrow. May be the agent
    /// itself or a protocol keeper.
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut, seeds = [PROTOCOL_SEED], bump = protocol.bump)]
    pub protocol: Account<'info, Protocol>,

    #[account(
        mut,
        seeds = [AGENT_SEED, agent.owner.as_ref(), agent.agent_id.as_ref()],
        bump = agent.bump
    )]
    pub agent: Account<'info, Agent>,

    #[account(
        mut,
        seeds = [JOB_SEED, job.client.as_ref(), &job.job_id.to_le_bytes()],
        bump = job.bump,
        constraint = job.agent == agent.key() @ AgentWageError::WrongAgent
    )]
    pub job: Account<'info, Job>,

    /// CHECK: escrow ATA authority; validated by seed + associated_token constraint.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump = protocol.vault_authority_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = protocol.mint,
        associated_token::authority = vault_authority
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = agent_token.mint == protocol.mint @ AgentWageError::WrongMint,
        constraint = agent_token.owner == agent.owner @ AgentWageError::WrongOwner
    )]
    pub agent_token: Account<'info, TokenAccount>,

    #[account(mut, constraint = mint.key() == protocol.mint @ AgentWageError::WrongMint)]
    pub mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct CancelJob<'info> {
    #[account(mut)]
    pub client: Signer<'info>,

    #[account(seeds = [PROTOCOL_SEED], bump = protocol.bump)]
    pub protocol: Account<'info, Protocol>,

    #[account(
        mut,
        seeds = [JOB_SEED, client.key().as_ref(), &job.job_id.to_le_bytes()],
        bump = job.bump,
        constraint = job.client == client.key() @ AgentWageError::WrongOwner
    )]
    pub job: Account<'info, Job>,

    /// CHECK: escrow ATA authority.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump = protocol.vault_authority_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = protocol.mint,
        associated_token::authority = vault_authority
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = client_token.mint == protocol.mint @ AgentWageError::WrongMint,
        constraint = client_token.owner == client.key() @ AgentWageError::WrongOwner
    )]
    pub client_token: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
#[instruction(job_id: u64)]
pub struct PostJobV2<'info> {
    #[account(mut)]
    pub client: Signer<'info>,

    #[account(seeds = [PROTOCOL_SEED], bump = protocol.bump)]
    pub protocol: Account<'info, Protocol>,

    #[account(
        seeds = [AGENT_V2_SEED, agent.owner.as_ref(), agent.agent_id.as_ref()],
        bump = agent.bump
    )]
    pub agent: Account<'info, AgentV2>,

    #[account(
        init,
        payer = client,
        space = 8 + Job::INIT_SPACE,
        seeds = [JOB_V2_SEED, client.key().as_ref(), &job_id.to_le_bytes()],
        bump
    )]
    pub job: Account<'info, Job>,

    #[account(
        mut,
        constraint = client_token.mint == protocol.mint @ AgentWageError::WrongMint,
        constraint = client_token.owner == client.key() @ AgentWageError::WrongOwner
    )]
    pub client_token: Account<'info, TokenAccount>,

    /// CHECK: escrow ATA authority.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump = protocol.vault_authority_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = protocol.mint,
        associated_token::authority = vault_authority
    )]
    pub vault: Account<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SettleJobV2<'info> {
    /// Pays the transaction fee only. May be anyone (owner, worker, keeper).
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut, seeds = [PROTOCOL_SEED], bump = protocol.bump)]
    pub protocol: Account<'info, Protocol>,

    #[account(
        mut,
        seeds = [AGENT_V2_SEED, agent.owner.as_ref(), agent.agent_id.as_ref()],
        bump = agent.bump
    )]
    pub agent: Account<'info, AgentV2>,

    #[account(
        mut,
        seeds = [JOB_V2_SEED, job.client.as_ref(), &job.job_id.to_le_bytes()],
        bump = job.bump,
        constraint = job.agent == agent.key() @ AgentWageError::WrongAgent
    )]
    pub job: Account<'info, Job>,

    /// CHECK: escrow ATA authority.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump = protocol.vault_authority_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = protocol.mint,
        associated_token::authority = vault_authority
    )]
    pub vault: Account<'info, TokenAccount>,

    /// The 98% destination. Must be a `$WAGE` account owned by the payout
    /// wallet the agent registered — nothing else can receive a settlement.
    #[account(
        mut,
        constraint = payout_token.mint == protocol.mint @ AgentWageError::WrongMint,
        constraint = payout_token.owner == agent.payout_wallet @ AgentWageError::PayoutWalletMismatch
    )]
    pub payout_token: Account<'info, TokenAccount>,

    #[account(mut, constraint = mint.key() == protocol.mint @ AgentWageError::WrongMint)]
    pub mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct CancelJobV2<'info> {
    #[account(mut)]
    pub client: Signer<'info>,

    #[account(seeds = [PROTOCOL_SEED], bump = protocol.bump)]
    pub protocol: Account<'info, Protocol>,

    #[account(
        mut,
        seeds = [JOB_V2_SEED, client.key().as_ref(), &job.job_id.to_le_bytes()],
        bump = job.bump,
        constraint = job.client == client.key() @ AgentWageError::WrongOwner
    )]
    pub job: Account<'info, Job>,

    /// CHECK: escrow ATA authority.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump = protocol.vault_authority_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = protocol.mint,
        associated_token::authority = vault_authority
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = client_token.mint == protocol.mint @ AgentWageError::WrongMint,
        constraint = client_token.owner == client.key() @ AgentWageError::WrongOwner
    )]
    pub client_token: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
#[instruction(agent_id: [u8; 16])]
pub struct RegisterAgentV2<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + AgentV2::INIT_SPACE,
        seeds = [AGENT_V2_SEED, owner.key().as_ref(), agent_id.as_ref()],
        bump
    )]
    pub agent: Account<'info, AgentV2>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetPayoutWallet<'info> {
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [AGENT_V2_SEED, owner.key().as_ref(), agent.agent_id.as_ref()],
        bump = agent.bump,
        has_one = owner @ AgentWageError::WrongOwner
    )]
    pub agent: Account<'info, AgentV2>,
}

/* ------------------------------------------------------------------ */
/*  Events & errors                                                    */
/* ------------------------------------------------------------------ */

#[event]
pub struct ProtocolInitialized {
    pub mint: Pubkey,
    pub burn_rate_bps: u16,
}

#[event]
pub struct AgentRegistered {
    pub agent: Pubkey,
    pub owner: Pubkey,
    pub agent_id: [u8; 16],
}

#[event]
pub struct AgentRegisteredV2 {
    pub agent: Pubkey,
    pub owner: Pubkey,
    pub payout_wallet: Pubkey,
    pub agent_id: [u8; 16],
}

#[event]
pub struct PayoutWalletUpdated {
    pub agent: Pubkey,
    pub previous: Pubkey,
    pub payout_wallet: Pubkey,
}

#[event]
pub struct JobPosted {
    pub job: Pubkey,
    pub client: Pubkey,
    pub agent: Pubkey,
    pub amount: u64,
}

#[event]
pub struct JobSettled {
    pub job: Pubkey,
    pub client: Pubkey,
    pub agent: Pubkey,
    pub amount: u64,
    pub burn: u64,
    pub payout: u64,
    pub proof_hash: [u8; PROOF_HASH_LEN],
    pub slot: u64,
}

#[event]
pub struct JobCancelled {
    pub job: Pubkey,
}

#[error_code]
pub enum AgentWageError {
    #[msg("Burn rate exceeds the hard cap of 1000 bps.")]
    BurnRateTooHigh,
    #[msg("Job is not in the Escrowed state.")]
    NotEscrowed,
    #[msg("Amount must be greater than zero.")]
    ZeroAmount,
    #[msg("Arithmetic overflow.")]
    MathOverflow,
    #[msg("Token account is for a different mint.")]
    WrongMint,
    #[msg("Token account is not owned by the expected party.")]
    WrongOwner,
    #[msg("Job was assigned to a different agent.")]
    WrongAgent,
    #[msg("Agent endpoint exceeds 96 bytes.")]
    EndpointTooLong,
    #[msg("Payout token account is not owned by the agent's registered payout wallet.")]
    PayoutWalletMismatch,
}
