use anchor_lang::prelude::*;
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3, CreateMasterEditionV3,
        CreateMetadataAccountsV3, Metadata,
    },
    token::{mint_to, Mint, MintTo, Token, TokenAccount},
};
use mpl_token_metadata::{
    pda::{find_master_edition_account, find_metadata_account},
    state::{DataV2, Creator},
};
declare_id!("6AzwUEPMk6gRtBuAebjv81rSoavR7PyDPxdMsBbA5y92");

#[program]
pub mod ai_nft_generator {
    use super::*;

    pub fn initialize_collection(
        ctx: Context<InitializeCollection>,
        name: String,
        symbol: String,
        uri: String,
        royalty_basis_points: u16,
        ai_model_endpoint: String,
    ) -> Result<()> {
        let collection = &mut ctx.accounts.collection;
        collection.authority = ctx.accounts.authority.key();
        collection.name = name;
        collection.symbol = symbol;
        collection.uri = uri;
        collection.royalty_basis_points = royalty_basis_points;
        collection.ai_model_endpoint = ai_model_endpoint;
        collection.total_minted = 0;
        collection.max_supply = 10000; // Default max supply
        collection.bump = *ctx.bumps.get("collection").unwrap();
        
        msg!("Collection initialized: {}", collection.name);
        Ok(())
    }

    pub fn generate_and_mint_nft(
        ctx: Context<GenerateAndMintNft>,
        prompt: String,
        name: String,
        description: String,
    ) -> Result<()> {
        let collection = &mut ctx.accounts.collection;
        
        // Check if we've reached max supply
        require!(
            collection.total_minted < collection.max_supply,
            ErrorCode::MaxSupplyReached
        );

        // Generate unique seed for this NFT
        let nft_seed = collection.total_minted;
        collection.total_minted += 1;

        // In a real implementation, you would:
        // 1. Call the AI service using the prompt and collection.ai_model_endpoint
        // 2. Upload the generated image to IPFS/Arweave
        // 3. Create metadata JSON with the image URI
        // For this example, we'll use a placeholder URI that includes the prompt hash
        let generated_uri = format!("https://api.yourservice.com/metadata/{}/{}", 
            collection.key(), 
            nft_seed
        );

        // Mint the token
        let mint_to_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.token_account.to_account_info(),
                authority: ctx.accounts.collection.to_account_info(),
            },
        );

        let collection_key = collection.key();
        let seeds = &[
            b"collection",
            collection_key.as_ref(),
            &[collection.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        mint_to(mint_to_ctx.with_signer(signer_seeds), 1)?;

        // Create metadata
        let creators = vec![Creator {
            address: collection.authority,
            verified: false,
            share: 100,
        }];

        let metadata = DataV2 {
            name: name.clone(),
            symbol: collection.symbol.clone(),
            uri: generated_uri,
            seller_fee_basis_points: collection.royalty_basis_points,
            creators: Some(creators),
            collection: None,
            uses: None,
        };

        let metadata_ctx = CpiContext::new(
            ctx.accounts.metadata_program.to_account_info(),
            CreateMetadataAccountsV3 {
                metadata: ctx.accounts.metadata.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                mint_authority: ctx.accounts.collection.to_account_info(),
                update_authority: ctx.accounts.collection.to_account_info(),
                payer: ctx.accounts.payer.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        );

        create_metadata_accounts_v3(
            metadata_ctx.with_signer(signer_seeds),
            metadata,
            true, // is_mutable
            true, // update_authority_is_signer
            None, // collection_details
        )?;

        // Create master edition
        let master_edition_ctx = CpiContext::new(
            ctx.accounts.metadata_program.to_account_info(),
            CreateMasterEditionV3 {
                edition: ctx.accounts.master_edition.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                update_authority: ctx.accounts.collection.to_account_info(),
                mint_authority: ctx.accounts.collection.to_account_info(),
                payer: ctx.accounts.payer.to_account_info(),
                metadata: ctx.accounts.metadata.to_account_info(),
                token_program: ctx.accounts.token_program.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        );

        create_master_edition_v3(
            master_edition_ctx.with_signer(signer_seeds),
            Some(0), // max_supply (0 for unlimited)
        )?;

        // Emit event for off-chain AI processing
        emit!(NftGenerationRequested {
            collection: collection.key(),
            mint: ctx.accounts.mint.key(),
            prompt: prompt,
            name: name,
            description: description,
            nft_number: nft_seed,
            ai_endpoint: collection.ai_model_endpoint.clone(),
        });

        msg!("NFT generated and minted: {} (#{}/{})", name, nft_seed + 1, collection.max_supply);
        Ok(())
    }

    pub fn update_ai_endpoint(
        ctx: Context<UpdateAiEndpoint>,
        new_endpoint: String,
    ) -> Result<()> {
        let collection = &mut ctx.accounts.collection;
        collection.ai_model_endpoint = new_endpoint;
        
        msg!("AI endpoint updated for collection: {}", collection.name);
        Ok(())
    }

    pub fn update_metadata_uri(
        ctx: Context<UpdateMetadataUri>,
        mint: Pubkey,
        new_uri: String,
    ) -> Result<()> {
        // This would be called after AI generation is complete
        // Implementation would update the metadata account with the final URI
        msg!("Metadata URI updated for mint: {}", mint);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeCollection<'info> {
    #[account(
        init,
        payer = authority,
        space = Collection::SPACE,
        seeds = [b"collection", authority.key().as_ref()],
        bump
    )]
    pub collection: Account<'info, Collection>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GenerateAndMintNft<'info> {
    #[account(
        mut,
        seeds = [b"collection", collection.authority.as_ref()],
        bump = collection.bump,
    )]
    pub collection: Account<'info, Collection>,

    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = collection,
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        init,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = recipient,
    )]
    pub token_account: Account<'info, TokenAccount>,

    /// CHECK: This is not dangerous because we don't read or write from this account
    #[account(
        mut,
        seeds = [
            b"metadata",
            metadata_program.key().as_ref(),
            mint.key().as_ref(),
        ],
        bump,
        seeds::program = metadata_program.key(),
    )]
    pub metadata: UncheckedAccount<'info>,

    /// CHECK: This is not dangerous because we don't read or write from this account
    #[account(
        mut,
        seeds = [
            b"metadata",
            metadata_program.key().as_ref(),
            mint.key().as_ref(),
            b"edition",
        ],
        bump,
        seeds::program = metadata_program.key(),
    )]
    pub master_edition: UncheckedAccount<'info>,

    /// CHECK: The recipient of the NFT
    pub recipient: UncheckedAccount<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub rent: Sysvar<'info, Rent>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    
    /// CHECK: Metaplex metadata program
    #[account(address = mpl_token_metadata::ID)]
    pub metadata_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct UpdateAiEndpoint<'info> {
    #[account(
        mut,
        seeds = [b"collection", authority.key().as_ref()],
        bump = collection.bump,
        has_one = authority,
    )]
    pub collection: Account<'info, Collection>,
    
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct UpdateMetadataUri<'info> {
    #[account(
        seeds = [b"collection", collection.authority.as_ref()],
        bump = collection.bump,
        has_one = authority,
    )]
    pub collection: Account<'info, Collection>,
    
    pub authority: Signer<'info>,
    
    /// CHECK: Metaplex metadata program
    #[account(address = mpl_token_metadata::ID)]
    pub metadata_program: UncheckedAccount<'info>,
}

#[account]
pub struct Collection {
    pub authority: Pubkey,
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub royalty_basis_points: u16,
    pub ai_model_endpoint: String,
    pub total_minted: u64,
    pub max_supply: u64,
    pub bump: u8,
}

impl Collection {
    pub const SPACE: usize = 8 + // discriminator
        32 + // authority
        4 + 64 + // name (String)
        4 + 16 + // symbol (String)
        4 + 200 + // uri (String)
        2 + // royalty_basis_points
        4 + 200 + // ai_model_endpoint (String)
        8 + // total_minted
        8 + // max_supply
        1; // bump
}

#[event]
pub struct NftGenerationRequested {
    pub collection: Pubkey,
    pub mint: Pubkey,
    pub prompt: String,
    pub name: String,
    pub description: String,
    pub nft_number: u64,
    pub ai_endpoint: String,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Maximum supply reached")]
    MaxSupplyReached,
    #[msg("Invalid AI endpoint")]
    InvalidAiEndpoint,
    #[msg("Unauthorized")]
    Unauthorized,
}



