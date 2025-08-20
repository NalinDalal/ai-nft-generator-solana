import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AiNftGenerator } from "../target/types/ai_nft_generator";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

describe("ai-nft-generator", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.AiNftGenerator as Program<AiNftGenerator>;
  const authority = provider.wallet.publicKey;

  it("Initialize Collection", async () => {
    const [collectionPDA] = PublicKey.findProgramAddressSync(
      [Buffer.from("collection"), authority.toBuffer()],
      program.programId
    );

    await program.methods
      .initializeCollection(
        "AI Art Collection",
        "AIAC",
        "https://api.example.com/collection",
        500, // 5% royalty
        "https://api.openai.com/v1/images/generations"
      )
      .accounts({
        collection: collectionPDA,
        authority: authority,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const collection = await program.account.collection.fetch(collectionPDA);
    console.log("Collection created:", collection.name);
  });

  it("Generate and Mint NFT", async () => {
    // Test implementation here
    console.log("Minting NFT...");
  });
});
