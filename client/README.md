# How to Run Your Anchor AI NFT Project

## Prerequisites Check

Make sure you have the code in place:

```bash
# Your project structure should look like:
ai-nft-generator/
├── Anchor.toml
├── Cargo.toml
├── programs/
│   └── ai-nft-generator/
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs  # <-- Your smart contract code goes here
└── tests/
    └── ai-nft-generator.ts
```

## Step 1: Project Setup and Configuration

### 1.1 Navigate to your project directory

```bash
cd ai-nft-generator
```

### 1.2 Generate Program Keypair

```bash
# Generate a new keypair for your program
anchor keys sync

# Or manually generate if needed
solana-keygen new --no-bip39-passphrase --outfile target/deploy/ai_nft_generator-keypair.json
```

### 1.3 Update Program ID

```bash
# Get your program ID
anchor keys list

# Copy the program ID and update it in two places:
# 1. In programs/ai-nft-generator/src/lib.rs (line 9)
# 2. In Anchor.toml (programs section)
```

**Update lib.rs:**

```rust
declare_id!("YOUR_ACTUAL_PROGRAM_ID_HERE");
```

**Update Anchor.toml:**

```toml
[programs.localnet]
ai_nft_generator = "YOUR_ACTUAL_PROGRAM_ID_HERE"

[programs.devnet]
ai_nft_generator = "YOUR_ACTUAL_PROGRAM_ID_HERE"
```

## Step 2: Build the Program

```bash
# Build the program
anchor build

# Expected output:
# Building program...
# Deploy complete!
```

### If build fails:

```bash
# Check for syntax errors
anchor build --verbose

# Clean and rebuild
anchor clean
anchor build
```

## Step 3: Choose Your Deployment Environment

### Option A: Local Development (Recommended for testing)

#### Terminal 1 - Start Local Validator:

```bash
# Start local Solana validator
solana-test-validator --reset

# Keep this terminal running
# You should see: "Ledger location: test-ledger"
```

#### Terminal 2 - Deploy and Test:

```bash
# Set config to localhost
solana config set --url localhost

# Check you have SOL
solana balance

# If balance is 0, airdrop some SOL
solana airdrop 10

# Deploy the program
anchor deploy

# Run tests
anchor test --skip-local-validator
```

### Option B: Devnet Development

```bash
# Set cluster to devnet
solana config set --url devnet

# Airdrop SOL (may need to run multiple times)
solana airdrop 2
solana airdrop 2

# Deploy to devnet
anchor deploy --provider.cluster devnet

# Test on devnet
anchor test --provider.cluster devnet --skip-local-validator
```

## Step 4: Verify Deployment

```bash
# Check if program is deployed
solana program show YOUR_PROGRAM_ID

# Check your wallet
solana balance
solana address

# Get program logs (useful for debugging)
solana logs YOUR_PROGRAM_ID
```

## Step 5: Create Basic Test File

Create `tests/ai-nft-generator.ts`:

## Step 6: Run Tests

```bash
# Install test dependencies
npm install

# Run the tests
anchor test

# Or if using yarn
yarn install
yarn test
```

## Step 7: Interactive Testing with Solana CLI

```bash
# Create a collection manually
solana program invoke YOUR_PROGRAM_ID initialize_collection \
  --account collection YOUR_COLLECTION_PDA \
  --account authority YOUR_WALLET_ADDRESS \
  --account system_program 11111111111111111111111111111111

# Check program accounts
solana program show YOUR_PROGRAM_ID --accounts
```

## Step 8: Frontend Integration (Optional)

Create a simple client to interact with your program:

```bash
# Create client directory
mkdir client
cd client
npm init -y

# Install dependencies
npm install @coral-xyz/anchor @solana/web3.js @solana/spl-token

# Create basic client
```

**client/index.js:**

## Common Commands Reference

```bash
# Project commands
anchor build              # Build the program
anchor deploy            # Deploy to configured cluster
anchor test              # Run tests
anchor clean             # Clean build artifacts

# Solana commands
solana config get        # Show current configuration
solana balance          # Show wallet balance
solana airdrop 5        # Request 5 SOL airdrop
solana logs PROGRAM_ID  # Show program logs
solana program show PROGRAM_ID # Show program info

# Development workflow
anchor build && anchor deploy && anchor test
```

## Troubleshooting Common Issues

### 1. Program ID Mismatch

```bash
# Make sure Program IDs match in:
# - lib.rs (declare_id!)
# - Anchor.toml (programs section)
# - Any client code

anchor keys sync  # This should fix mismatches
```

### 2. Insufficient SOL

```bash
solana airdrop 10  # Get more SOL for transactions
```

### 3. Test Failures

```bash
# Run with verbose output
anchor test --verbose

# Check validator logs
solana logs YOUR_PROGRAM_ID
```

### 4. Deploy Issues

```bash
# Make sure validator is running (for localhost)
solana cluster-version

# For devnet, check network status
solana ping
```

## Expected Output

When everything works correctly, you should see:

```bash
$ anchor test
Found anchor workspace at /path/to/ai-nft-generator
Building program...
Deploy complete!
Running tests...

ai-nft-generator
Collection PDA: 7x8ZQf6B...
Authority: 9WzDXwBB...
Transaction signature: 5KJHGfd...
Collection created: {
  name: 'AI Art Collection',
  symbol: 'AIAC',
  totalMinted: '0',
  maxSupply: '10000'
}
    ✓ Initialize Collection (892ms)

1 passing (1s)
```

Your AI NFT program is now running and ready for interaction!
