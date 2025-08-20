import { Buffer } from "buffer";
globalThis.Buffer = Buffer;

import * as anchor from "@coral-xyz/anchor";
import { Connection, clusterApiUrl, Keypair } from "@solana/web3.js";
import { readFileSync } from "fs";

// load wallet
const walletKeypair = Keypair.fromSecretKey(
  Uint8Array.from(JSON.parse(readFileSync(process.env.ANCHOR_WALLET, "utf8")))
);

const connection = new Connection(clusterApiUrl("devnet"), "confirmed");

const provider = new anchor.AnchorProvider(
  connection,
  new anchor.Wallet(walletKeypair),
  { commitment: "confirmed" }
);
anchor.setProvider(provider);

const program = anchor.workspace.AiNftGenerator;
console.log("Program ID:", program.programId.toBase58());

