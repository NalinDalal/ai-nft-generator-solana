// ai-service.js
import * as anchor from "@coral-xyz/anchor";
import { Connection } from "@solana/web3.js";
import { Buffer } from "buffer";

// polyfill for Buffer (Anchor + web3 often rely on it)
globalThis.Buffer = Buffer;

class AIService {
  constructor() {
    // connect to Solana Devnet
    this.connection = new Connection(
      "https://api.devnet.solana.com",
      "confirmed"
    );
  }

  async listenForNFTRequests() {
    console.log("Listening for NFT generation requests...");

    // listen to all logs on Devnet
    this.connection.onLogs("all", (logs, ctx) => {
      if (logs.logs.some((log) => log.includes("NftGenerationRequested"))) {
        console.log("🚀 Detected NftGenerationRequested event!");
        this.processAIGeneration({ logs, ctx });
      }
    });
  }

  async processAIGeneration(eventData) {
    // 1. Extract prompt from eventData (depends on your program log format)
    // 2. Call AI model API (OpenAI, Stability, Midjourney proxy, etc.)
    // 3. Upload generated image to IPFS/Arweave
    // 4. Send transaction to update metadata on-chain
    console.log("⚡ Processing AI generation event:", eventData);
  }
}

new AIService().listenForNFTRequests();
