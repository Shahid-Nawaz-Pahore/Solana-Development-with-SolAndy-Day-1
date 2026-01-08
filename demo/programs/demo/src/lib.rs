use anchor_lang::prelude::*;

declare_id!("5e7v9h8pKHe3uTdWt78xn9CwZWH41ETvWXAcoVNEdt5m");

#[program]
pub mod demo {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
