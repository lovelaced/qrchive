# qrchive - Verified Blockchain Transfer Receipts

A PolkaVM smart contract that generates professional, verifiable receipts for blockchain transfers with embedded QR codes.

## Features

- **Verified Transfers**: Send value on Polkadot and receive permanent, immutable receipts
- **4 Professional Receipt Styles**:
  - `0` - **Business**: Official document with integrated text, ornate wax seal, security grid pattern
  - `1` - **Minimal**: Scandinavian/Apple aesthetic, generous whitespace, clean lines
  - `2` - **Organic**: Eco-friendly earth tones, natural textures, flowing curves
  - `3` - **Technical**: Digital fintech style, neon accents, glassmorphism, circuit patterns
- **Scannable QR Code**: Links directly to block on BlockScout
- **Full Addresses**: Complete sender/recipient addresses (no truncation)
- **Block Number Storage**: Enables on-chain transaction verification
- **On-Chain Proof**: All receipts stored permanently and immutably

## Contract Functions

### `sendWithReceipt(address recipient, uint8 style) payable returns (uint256)`
Send value to a recipient and create a verified receipt. Returns the receipt ID.
- **recipient**: Destination address (receives the funds)
- **style**: Receipt style (0-3)
- **msg.value**: Amount to send (must be > 0)

### `getReceipt(uint256 receiptId) view returns (string)`
Retrieve the complete SVG receipt as a string.

### `getReceiptCount() view returns (uint256)`
Get the total number of receipts created.

### `getReceiptData(uint256 receiptId) view returns (tuple)`
Get raw receipt data:
- `address from`: Sender address
- `address to`: Recipient address
- `uint256 value`: Amount sent (in wei)
- `uint256 timestamp`: Block timestamp
- `uint8 style`: Receipt style used
- `uint256 blockNumber`: Block number where transaction occurred

## Building the Contract

### Prerequisites

1. Rust nightly toolchain:
```bash
rustup toolchain install nightly-2024-11-19
rustup component add rust-src --toolchain nightly-2024-11-19
```

2. PolkaVM tools:
```bash
cargo install polkatool
```

### Build

```bash
./build.sh
```

This produces a PolkaVM bytecode file (~50KB).

## Deployment to Paseo TestNet

### Prerequisites

1. Install Node.js dependencies:
```bash
npm install
```

2. Get PAS tokens from a Paseo faucet

3. Set up your environment:
```bash
cp .env.example .env
# Edit .env and add your PRIVATE_KEY
```

### Deploy

```bash
npm run deploy:paseo
```

This will:
- Deploy the contract to Paseo TestNet
- Save deployment info with contract address
- Display BlockScout link

## Network Information

- **Network Name**: Polkadot Hub TestNet (Paseo)
- **Currency Symbol**: PAS
- **Chain ID**: 420420422
- **RPC URL**: https://testnet-passet-hub-eth-rpc.polkadot.io
- **Block Explorer**: https://blockscout-passet-hub.parity-testnet.parity.io/

## Frontend Application

A Next.js frontend is included in `qrchive-ui/`:

```bash
cd qrchive-ui
npm install
npm run dev
```

Features:
- Connect wallet (RainbowKit integration)
- Send verified transfers
- View receipt gallery
- Download receipts as SVG
- Scan QR codes for verification

## QR Code Contents

Each receipt includes a QR code encoding:
```
https://blockscout-passet-hub.parity-testnet.parity.io/block/{blockNumber}
```

Scan to view the block containing your transaction on BlockScout.

## Technical Details

- **Built for**: PolkaVM (pallet-revive)
- **Language**: Rust (no_std)
- **QR Library**: qrcodegen-no-heap
- **Heap Allocator**: SimpleAlloc (1MB)
- **Contract Size**: ~52KB
- **Receipt Storage**: Fully on-chain, immutable

## Receipt Generation

Receipts use deterministic visual generation from:
- `keccak256(from + to + value + timestamp + salt)`

This ensures:
- Unique visuals for each transaction
- Reproducible from receipt data
- No external randomness required
- Cryptographic uniqueness guarantee

## License

MIT
