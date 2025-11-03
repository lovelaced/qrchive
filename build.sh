#!/bin/bash
set -e

# Build the contract
cargo build --release --bin qrchive

# Link it
polkatool link --strip --output qrchive.polkavm \
    target/riscv64emac-unknown-none-polkavm/release/qrchive

echo "Contract built successfully: qrchive.polkavm"
