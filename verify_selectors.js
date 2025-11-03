const { ethers } = require('ethers');

// Define the ABI for all our functions
const abi = [
    "function sendWithReceipt(address recipient, uint8 style) payable returns (uint256)",
    "function getReceipt(uint256 receiptId) view returns (string)",
    "function getReceiptCount() view returns (uint256)",
    "function getReceiptData(uint256 receiptId) view returns (tuple(address from, address to, uint256 value, uint256 timestamp, uint8 style))"
];

// Our hardcoded selectors from the contract (updated)
const contractSelectors = {
    sendWithReceipt: [0xac, 0x3c, 0x19, 0x97],
    getReceipt: [0xb6, 0x3e, 0x6a, 0xc3],
    getReceiptCount: [0x04, 0x08, 0x75, 0xfc],
    getReceiptData: [0xa0, 0x39, 0xcd, 0xdf]
};

console.log('Verifying qrchive function selectors...\n');

// Create interface
const iface = new ethers.Interface(abi);

// Track any mismatches
let mismatches = 0;

// Verify each function
for (const func of abi) {
    try {
        // Parse function signature to get the name
        const match = func.match(/function\s+(\w+)/);
        if (!match) continue;

        const functionName = match[1];
        const fragment = iface.getFunction(functionName);

        // Get the selector from ethers (first 4 bytes of keccak256 hash)
        const sighash = fragment.selector;
        const ethersSelectorBytes = ethers.getBytes(sighash);

        // Get our hardcoded selector
        const ourSelector = contractSelectors[functionName];

        if (ourSelector) {
            // Convert our array to hex string for comparison
            const ourSelectorHex = '0x' + ourSelector.map(b => b.toString(16).padStart(2, '0')).join('');

            // Check if they match
            const match = ourSelectorHex === sighash;

            console.log(`${functionName}:`);
            console.log(`  Contract: ${ourSelectorHex}`);
            console.log(`  Ethers:   ${sighash}`);
            console.log(`  Status:   ${match ? '✅ MATCH' : '❌ MISMATCH'}`);

            if (!match) {
                mismatches++;
                // Show the correct selector as a Rust array
                const correctBytes = Array.from(ethersSelectorBytes);
                const rustArray = `[${correctBytes.map(b => '0x' + b.toString(16).padStart(2, '0')).join(', ')}]`;
                console.log(`  Correct:  ${rustArray}`);
            }
            console.log('');
        } else {
            console.log(`${functionName}: ❓ Not found in contract selectors\n`);
        }
    } catch (e) {
        console.log(`Error processing ${func}: ${e.message}\n`);
    }
}

console.log('='.repeat(50));
if (mismatches === 0) {
    console.log('✅ All selectors match! Your contract is ready to deploy.');
} else {
    console.log(`❌ Found ${mismatches} mismatches. Please update the contract selectors.`);
    console.log('\nTo fix, update the selectors in src/lib.rs with the correct values shown above.');
}

// Also show the function signatures for reference
console.log('\n' + '='.repeat(50));
console.log('Function signatures for reference:\n');
for (const func of abi) {
    const match = func.match(/function\s+(\w+)/);
    if (match) {
        const functionName = match[1];
        const fragment = iface.getFunction(functionName);
        console.log(`${functionName}: ${fragment.selector}`);
    }
}
