use anchor_lang::prelude::*;

declare_id!("BgwRgrxsQAAaMXKa3uU9HcwqS2JuqXGzZ2K2aDrAJ2ur");

#[program]
pub mod todo {


    use super::*;

    pub fn create_note(ctx:Context<CreateNote>,title:String,content:String) -> Result<()>{
        let note = &mut ctx.accounts.note;
        let clock=Clock::get().unwrap();
        require!(note.title.len()<=100,ErrorCode::TitleTooLong);
        require!(note.content.len()<=1000,ErrorCode::ContentTooLong);
        require!(title.len()>0,ErrorCode::TitleEmpty);
        require!(content.len()>0,ErrorCode::ContentEmpty);
        note.created_at = clock.unix_timestamp;
        note.updated_at = clock.unix_timestamp;
        note.author = ctx.accounts.owner.key();
        note.title = title;
        note.content = content;
        msg!("Note created with title: {} and content: {}", note.title, note.content);


        Ok(())

    }
    pub fn update_note(ctx: Context<UpdateNote>,content: String)->Result<()>{
        let note=&mut ctx.accounts.note;
        let clock=Clock::get().unwrap();
        require!(note.author==ctx.accounts.owner.key(),ErrorCode::NotOwner);
        note.content = content;

        note.updated_at = clock.unix_timestamp;
        msg!("Note updated with title: {} and content: {}", note.title, note.content);

        Ok(())
    }
    pub fn delete_note(ctx: Context<DeleteNote>)->Result<()>{
        let note=&ctx.accounts.note;
        require!(note.author==ctx.accounts.owner.key(),ErrorCode::NotOwner);
        msg!("Note deleted ");

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(title: String, content: String)] 
pub struct CreateNote<'info> {
    #[account(
        init,
        payer=owner,
        space=8+Note::INIT_SPACE,
        seeds=[b"note", owner.key().as_ref(), title.as_bytes()],
        bump
    )]
    pub note: Account<'info,Note>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateNote<'info>{
    #[account(mut,
    seeds=[b"note",owner.key().as_ref(),note.title.as_bytes()],
    bump,
    )]
    pub note: Account<'info,Note>,
    #[account(mut)]
    pub owner: Signer<'info>,
}


#[derive(Accounts)]
pub struct DeleteNote<'info>{
    #[account(
        mut,
        seeds=[b"note",owner.key().as_ref(),note.title.as_bytes()],
        bump,
        close=owner

    )]
    pub note: Account<'info,Note>,
    #[account(mut)]
    pub owner: Signer<'info>,
}




#[account]
#[derive(InitSpace)]
pub struct Note{
   pub author: Pubkey,
   #[max_len(100)]
   pub title:String,
    #[max_len(1000)]
   pub content: String,
   pub created_at: i64,
   pub updated_at: i64,

}


#[error_code]
pub enum ErrorCode{
    #[msg("Title too long")]
    TitleTooLong,
    #[msg("Content too long")]
    ContentTooLong,
    #[msg("Title is empty")]
    TitleEmpty,
        #[msg("Content is empty")]
    ContentEmpty,
    #[msg("Not owner")]
    NotOwner
}

