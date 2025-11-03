# qrchive - Frontend

Professional web interface for verified blockchain transfer receipts.

## Features

- **Connect Wallet**: RainbowKit integration with custom styling
- **Send Transfers**: Create verified receipts with 4 professional styles
- **Receipt Gallery**: Browse all verified transactions
- **Download Receipts**: Export SVG receipts
- **QR Code Scanning**: Verify transactions on BlockScout
- **Responsive Design**: Mobile-first, works on all devices
- **Dark Mode Ready**: Professional color system

## Getting Started

### Prerequisites

- Node.js 18+ and npm

### Local Development

1. Install dependencies:
```bash
npm install
```

2. Set up environment variables:
```bash
cp .env.example .env.local
# Edit .env.local and add your WalletConnect Project ID
```

3. Run development server:
```bash
npm run dev
```

Open [http://localhost:3000](http://localhost:3000)

## Deploy to Vercel

### One-Click Deploy

[![Deploy with Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https://github.com/YOUR_USERNAME/qrchive)

### Using Vercel CLI

1. Install Vercel CLI:
```bash
npm install -g vercel
```

2. Deploy from this directory:
```bash
vercel
```

3. Follow the prompts:
   - Link to existing project or create new
   - Select the `receiptchain-ui` directory as root
   - Keep default build settings

4. Set environment variables in Vercel dashboard or via CLI:
```bash
vercel env add NEXT_PUBLIC_CONTRACT_ADDRESS
vercel env add NEXT_PUBLIC_WALLETCONNECT_PROJECT_ID
```

### Environment Variables

Required:
- **NEXT_PUBLIC_CONTRACT_ADDRESS** - qrchive contract address (e.g., `0xedB3...`)
- **NEXT_PUBLIC_WALLETCONNECT_PROJECT_ID** - Get from [WalletConnect Cloud](https://cloud.walletconnect.com)

Optional (defaults provided):
- **NEXT_PUBLIC_CHAIN_ID** - `420420422`
- **NEXT_PUBLIC_RPC_URL** - `https://testnet-passet-hub-eth-rpc.polkadot.io`
- **NEXT_PUBLIC_BLOCK_EXPLORER** - `https://blockscout-passet-hub.parity-testnet.parity.io`

### Production Deployment

For production:

1. Update contract address to mainnet deployment
2. Change RPC URL to mainnet
3. Update chain ID
4. Add production WalletConnect project ID
5. Deploy:
```bash
vercel --prod
```

## Tech Stack

- **Framework**: Next.js 14 (App Router)
- **Styling**: Tailwind CSS + shadcn/ui
- **Web3**: wagmi v2 + viem + RainbowKit
- **State**: TanStack Query
- **Animations**: Framer Motion
- **TypeScript**: Full type safety

## Project Structure

```
qrchive-ui/
├── app/                   # Next.js app router
│   ├── layout.tsx        # Root layout with providers
│   ├── page.tsx          # Main page
│   └── globals.css       # Global styles + design tokens
├── components/
│   ├── ui/               # shadcn/ui components
│   ├── send-receipt.tsx  # Transfer form
│   ├── receipt-viewer.tsx # Receipt display
│   ├── receipt-gallery.tsx # Gallery grid
│   ├── custom-connect-button.tsx # Wallet connection
│   └── providers.tsx     # Web3 providers
└── lib/
    ├── wagmi.ts          # Web3 configuration
    ├── contract.ts       # Contract hooks
    ├── qrchive_abi.json  # Contract ABI
    └── utils.ts          # Utilities
```

## Design System

Based on fintech UX research (Stripe, Coinbase, Mercury):

- **Colors**: Blue primary (#2563eb) for trust
- **Typography**: Inter (body) + JetBrains Mono (addresses)
- **Spacing**: 8px base grid system
- **Components**: Shadcn/ui with custom theme
- **Interactions**: 150-200ms transitions
- **Trust Signals**: Professional language, clear hierarchy

## Browser Support

- Chrome/Edge 90+
- Firefox 88+
- Safari 14+
- Mobile browsers (iOS Safari, Chrome Android)

## License

MIT
