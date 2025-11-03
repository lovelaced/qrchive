import { ethers } from 'ethers';
import * as fs from 'fs';
import * as dotenv from 'dotenv';

dotenv.config();

// Paseo TestNet configuration
const PASEO_RPC_URL = 'https://testnet-passet-hub-eth-rpc.polkadot.io';
const PASEO_CHAIN_ID = 420420422;
const PRIVATE_KEY = process.env.PRIVATE_KEY || '';

async function main() {
  console.log('📝 Deploying qrchive - Verified Transfer Receipt Contract to Paseo TestNet\n');

  const provider = new ethers.JsonRpcProvider(PASEO_RPC_URL);
  const wallet = new ethers.Wallet(PRIVATE_KEY, provider);

  // Verify network
  const network = await provider.getNetwork();
  console.log('Network:', network.name);
  console.log('Chain ID:', network.chainId.toString());

  if (network.chainId !== BigInt(PASEO_CHAIN_ID)) {
    throw new Error(`Wrong network! Expected chain ID ${PASEO_CHAIN_ID}, got ${network.chainId}`);
  }

  console.log('Deployer:', wallet.address);
  const balance = await provider.getBalance(wallet.address);
  console.log('Balance:', ethers.formatEther(balance), 'PAS\n');

  if (balance === 0n) {
    console.log('⚠️  Warning: Your account has no PAS tokens!');
    console.log('Get testnet PAS tokens from a faucet before deploying.');
    process.exit(1);
  }

  // Read contract bytecode
  const bytecode = fs.readFileSync('qrchive.polkavm');
  console.log('Contract size:', bytecode.length, 'bytes');

  // Deploy contract
  console.log('\n📝 Deploying contract to Paseo TestNet...');
  const tx = await wallet.sendTransaction({
    data: '0x' + bytecode.toString('hex'),
  });

  console.log('Transaction hash:', tx.hash);
  console.log('Waiting for confirmation...');

  const receipt = await tx.wait();
  console.log('✅ Contract deployed!');
  console.log('Contract address:', receipt!.contractAddress);
  console.log('Gas used:', receipt!.gasUsed.toString());

  console.log('\n🎉 Deployment complete!');
  console.log('Contract address:', receipt!.contractAddress);

  console.log('\nView on BlockScout:');
  console.log(`https://blockscout-passet-hub.parity-testnet.parity.io/address/${receipt!.contractAddress}`);

  console.log('\nContract features:');
  console.log('- Verified transfers with permanent receipts');
  console.log('- 4 professional styles: Business, Minimal, Organic, Technical');
  console.log('- Scannable QR code linking to block on BlockScout');
  console.log('- Full addresses and transaction details');
  console.log('- Immutable on-chain storage');

  console.log('\nUsage:');
  console.log('1. sendWithReceipt(recipient, style) - Send verified transfer (payable)');
  console.log('   - style: 0=Business, 1=Minimal, 2=Organic, 3=Technical');
  console.log('2. getReceipt(receiptId) - Get SVG receipt');
  console.log('3. getReceiptCount() - Get total receipts');
  console.log('4. getReceiptData(receiptId) - Get receipt details');

  // Save deployment info
  const deploymentInfo = {
    address: receipt!.contractAddress,
    deploymentTx: tx.hash,
    deployer: wallet.address,
    timestamp: new Date().toISOString(),
    network: 'paseo',
    chainId: PASEO_CHAIN_ID,
    rpcUrl: PASEO_RPC_URL,
    blockExplorer: `https://blockscout-passet-hub.parity-testnet.parity.io/address/${receipt!.contractAddress}`
  };

  fs.writeFileSync(
    'qrchive_deployment_paseo.json',
    JSON.stringify(deploymentInfo, null, 2)
  );

  console.log('\nDeployment info saved to qrchive_deployment_paseo.json');

  console.log('\nNext steps:');
  console.log('1. Send a verified transfer to create your first receipt');
  console.log('2. Scan the QR code to verify on BlockScout');
  console.log('3. View and download receipts from the gallery');
}

main().catch(console.error);
