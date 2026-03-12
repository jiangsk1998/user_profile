use anchor_lang::prelude::*;

declare_id!("Fz9xumwC7JQoBqe5SfpLymmywahXE4aKMCNefd8YTHfk");

#[program]
pub mod smart_contract {
    use super::*;

    //指令1 创建用户资料
    pub fn create_profile(ctx: Context<CreateProfile>, name: String) -> Result<()> {
        let profile = &mut ctx.accounts.profile;
        profile.name = name;
        profile.authority = ctx.accounts.user.key(); //记录所有者
        profile.balance = 0;
        profile.bump = ctx.bumps.profile;

        msg!("Profile created at PDA: {}", profile.key());

        Ok(())
    }

    // 指令2 更新余额
    pub fn update_profile(ctx: Context<UpdateBalance>, amount: u64) -> Result<()> {
        let profile = &mut ctx.accounts.profile;
        profile.balance += amount;
        msg!("Balance updated to: {}", profile.balance);
        Ok(())
    }

    // 指令3 更新名字
    pub fn update_name(ctx: Context<UpdateName>, name: String) -> Result<()> {
        let profile = &mut ctx.accounts.profile;
        profile.name = name;
        Ok(())
    }
}

///指令3的账户列表-更新用户名
#[derive(Accounts)]
pub struct UpdateName<'info> {
    #[account(
    mut,
    seeds =  [b"profile", authority.key().as_ref()],  //PDA种子 要用创建时相同的种子找到PDA
    bump = profile.bump,
    has_one = authority)]
    pub profile: Account<'info, UserProfile>,
    pub authority: Signer<'info>,
}

///指令2的账户列表
#[derive(Accounts)]
pub struct UpdateBalance<'info> {
    #[account(
        mut,
        has_one = authority,//profile（该字段） profile.authority == authority.key()
        // 就这么简单。它就是把数据账户里存的某个字段，和你传入的另一个账户的公钥做等值比较。
    )]
    pub profile: Account<'info, UserProfile>, //
    pub authority: Signer<'info>, //调用者
}

///指令1的账户列表
#[derive(Accounts)]
pub struct CreateProfile<'info> {
    #[account(
    init,  //init约束 创建profile账户
    payer = user,
    space = 8+32+8+(4+50)+1 , // discriminator + Pubkey + u64 + String(最大50)
    seeds =  [b"profile", user.key().as_ref()],  //PDA种子
    bump   //Anchor自动计算
    )]
    pub profile: Account<'info, UserProfile>,
    #[account(mut)] // mut：因为 user 要付 SOL（余额会减少）
    pub user: Signer<'info>, // 调用者必须签名  //调用者 也是pda的种子之一
    pub system_program: Program<'info, System>, // 创建账户需要 System Program
}

///链上数据结构
#[account]
pub struct UserProfile {
    pub authority: Pubkey, //所有者
    pub balance: u64,
    pub name: String,
    pub bump: u8, //1字节
}
